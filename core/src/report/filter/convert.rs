//! `convert(amount, commodity)` and `convert(amount, commodity, date)`:
//! converts an amount into the commodity, with the rate as of the date.
//! Without `date`, the rate is as of the date of the transaction.
//!
//! The CEL function can't reach the price database, as it has to be
//! `'static`. Instead it finds the rates in a [`Rates`] table, which the
//! filter exposes through a hidden variable. When a commodity or a rate is
//! missing there, it records a request and fails.
//! [`PostingFilter::matches`](super::PostingFilter::matches) then answers the
//! requests out of the price database with [`Rates::resolve_pending`], and
//! evaluates the expression again.
//!
//! A [`Rates`] table lives as long as the query, so each rate is looked up
//! once however many postings need it.

use std::{
    any::Any,
    collections::{BTreeMap, HashMap},
    sync::{Arc, LazyLock, Mutex, MutexGuard},
};

use cel::{
    Context, ExecutionError, FunctionContext,
    common::{
        types::{CelString, CelTimestamp, Type},
        value::{CowVal, StaticVal, Val},
    },
};
use jiff::civil::Date;
use rust_decimal::Decimal;

use crate::report::{ReportContext, SingleAmount, price_db::PriceRepository};

use super::amount::AmountVal;

/// Name of the variable holding [`TxnRates`]. It isn't a valid identifier,
/// so the expression can't refer to it.
pub(super) const RATES_VARIABLE: &str = "@okane.rates";

const FUNCTION: &str = "convert";

static RATES_TYPE: LazyLock<Type> = LazyLock::new(|| Type::new_opaque_type("okane.Rates"));

/// Rate to convert one unit of `from` into `to` as of `date`.
/// Both commodities are canonical names.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RateKey {
    from: String,
    to: String,
    date: Date,
}

/// What `convert()` needed and didn't find in the table.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Request {
    /// Canonical name of the commodity, which may be an alias.
    Commodity(String),
    Rate(RateKey),
}

#[derive(Debug, Default)]
struct RateTable {
    /// Canonical names of the commodities asked so far, or the error.
    commodities: HashMap<String, Result<String, String>>,
    /// Rates asked so far, or the reason why it's not available.
    rates: HashMap<RateKey, Result<Decimal, String>>,
    /// What the last evaluation missed.
    pending: Vec<Request>,
}

impl RateTable {
    fn request(&mut self, request: Request) -> ExecutionError {
        let msg = match &request {
            Request::Commodity(name) => format!("commodity {name} is not loaded"),
            Request::Rate(key) => format!(
                "rate of {} into {} at {} is not loaded",
                key.from, key.to, key.date
            ),
        };
        if !self.pending.contains(&request) {
            self.pending.push(request);
        }
        ExecutionError::function_error(FUNCTION, msg)
    }
}

/// Rates `convert()` uses, shared through a query.
#[derive(Debug, Clone, Default)]
pub(in crate::report) struct Rates(Arc<Mutex<RateTable>>);

impl Rates {
    fn table(&self) -> MutexGuard<'_, RateTable> {
        // The table stays consistent even if a holder of the lock panicked.
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Looks what the last evaluation missed up in the price database.
    /// Returns `false` if the evaluation missed nothing.
    pub(super) fn resolve_pending<'ctx>(
        &self,
        ctx: &ReportContext<'ctx>,
        price_repos: &mut PriceRepository<'ctx>,
    ) -> bool {
        let mut table = self.table();
        if table.pending.is_empty() {
            return false;
        }
        for request in std::mem::take(&mut table.pending) {
            match request {
                Request::Commodity(name) => {
                    let canonical = resolve_commodity(ctx, &name).map(str::to_string);
                    table.commodities.insert(name, canonical);
                }
                Request::Rate(key) => {
                    let rate = lookup_rate(ctx, price_repos, &key);
                    table.rates.insert(key, rate);
                }
            }
        }
        true
    }

    fn convert(
        &self,
        amount: &AmountVal,
        to: &str,
        date: Date,
    ) -> Result<AmountVal, ExecutionError> {
        let mut table = self.table();
        // Check the commodity even when there's nothing to convert.
        let to = match table.commodities.get(to) {
            Some(Ok(canonical)) => canonical.clone(),
            Some(Err(msg)) => return Err(ExecutionError::function_error(FUNCTION, msg)),
            None => return Err(table.request(Request::Commodity(to.to_string()))),
        };
        let mut total = Decimal::ZERO;
        let mut missing = None;
        for (commodity, value) in amount.iter() {
            if commodity == to {
                total += value;
                continue;
            }
            let key = RateKey {
                from: commodity.to_string(),
                to: to.clone(),
                date,
            };
            match table.rates.get(&key) {
                Some(Ok(rate)) => total += value * rate,
                Some(Err(msg)) => return Err(ExecutionError::function_error(FUNCTION, msg)),
                // Go on, to ask for all the missing rates at once.
                None => missing = Some(table.request(Request::Rate(key))),
            }
        }
        if let Some(err) = missing {
            return Err(err);
        }
        Ok(AmountVal::from_values(BTreeMap::from([(to, total)])))
    }
}

fn resolve_commodity<'ctx>(ctx: &ReportContext<'ctx>, name: &str) -> Result<&'ctx str, String> {
    ctx.commodities
        .resolve(name)
        .and_then(|tag| ctx.commodities.get(tag))
        .map(|commodity| commodity.as_str())
        .ok_or_else(|| format!("commodity {name} not found"))
}

fn lookup_rate<'ctx>(
    ctx: &ReportContext<'ctx>,
    price_repos: &mut PriceRepository<'ctx>,
    key: &RateKey,
) -> Result<Decimal, String> {
    let resolve = |name: &str| {
        ctx.commodities
            .resolve(name)
            .ok_or_else(|| format!("commodity {name} not found"))
    };
    let from = resolve(&key.from)?;
    let to = resolve(&key.to)?;
    price_repos
        .convert_single(
            ctx,
            SingleAmount::from_value(from, Decimal::ONE),
            to,
            key.date,
        )
        .map(|converted| converted.value)
        .map_err(|e| e.to_string())
}

/// [`Rates`] of the query, along with the date of the transaction for
/// `convert()` without date. Bound to [`RATES_VARIABLE`].
#[derive(Debug, Clone)]
pub(super) struct TxnRates {
    rates: Rates,
    date: Date,
}

impl TxnRates {
    pub(super) fn new(rates: &Rates, date: Date) -> Self {
        Self {
            rates: rates.clone(),
            date,
        }
    }
}

impl TxnRates {
    pub(super) fn rates(&self) -> &Rates {
        &self.rates
    }
}

impl Val for TxnRates {
    fn get_type(&self) -> &Type {
        <Self as Val>::cel_type()
    }

    fn cel_type() -> &'static Type {
        &RATES_TYPE
    }

    fn clone_as_boxed<'v>(&self) -> Box<dyn Val + 'v>
    where
        Self: 'v,
    {
        Box::new(self.clone())
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
}

impl StaticVal for TxnRates {}

fn unexpected_type(got: &dyn Val, want: &Type) -> ExecutionError {
    ExecutionError::UnexpectedType {
        got: got.get_type().name().to_string(),
        want: want.name().to_string(),
    }
}

fn convert<'context, 'call>(
    ftx: &mut FunctionContext<'context, 'call>,
) -> Result<CowVal<'context, 'call>, ExecutionError> {
    let (amount, commodity, date) = match ftx.args.as_slice() {
        [amount, commodity] => (amount, commodity, None),
        [amount, commodity, date] => (amount, commodity, Some(date)),
        args => {
            return Err(ftx.error(format!("expected 2 or 3 arguments, got {}", args.len())));
        }
    };
    let amount = amount
        .downcast_ref::<AmountVal>()
        .ok_or_else(|| unexpected_type(amount.as_ref(), AmountVal::cel_type()))?;
    let commodity = commodity
        .downcast_ref::<CelString>()
        .ok_or_else(|| unexpected_type(commodity.as_ref(), CelString::cel_type()))?;
    let date = date
        .map(|date| {
            let t = date
                .downcast_ref::<CelTimestamp>()
                .ok_or_else(|| unexpected_type(date.as_ref(), CelTimestamp::cel_type()))?;
            super::timestamp_date(t.inner()).map_err(|e| ftx.error(format!("invalid date: {e}")))
        })
        .transpose()?;
    let rates = ftx
        .ptx
        .get_variable(RATES_VARIABLE)
        .ok_or_else(|| ftx.error("rates are not available"))?;
    let rates = rates
        .downcast_ref::<TxnRates>()
        .ok_or_else(|| ftx.error("rates are not available"))?;
    let converted = rates
        .rates
        .convert(amount, commodity.inner(), date.unwrap_or(rates.date))?;
    Ok(CowVal::owned(converted))
}

/// Function taking the arguments as they are. `convert()` needs that to
/// reach the variable, and to take two or three arguments.
type RawFunction = Box<
    dyn for<'context, 'call> Fn(
            &mut FunctionContext<'context, 'call>,
        ) -> Result<CowVal<'context, 'call>, ExecutionError>
        + Send
        + Sync,
>;

/// Registers `convert()` on the root context.
pub(super) fn register(root: &mut Context<'static, 'static>) {
    let function: RawFunction = Box::new(convert);
    root.add_function(FUNCTION, function)
        .expect("convert() must not conflict with the standard library");
}

#[cfg(test)]
mod tests {
    use super::*;

    use jiff::civil::date;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;

    fn amount(values: &[(&str, Decimal)]) -> AmountVal {
        AmountVal::from_values(values.iter().map(|(k, v)| (k.to_string(), *v)).collect())
    }

    #[test]
    fn convert_requests_every_missing_rate_at_once() {
        let rates = Rates::default();
        rates
            .table()
            .commodities
            .insert("JPY".to_string(), Ok("JPY".to_string()));
        let mixed = amount(&[("CHF", dec!(1)), ("JPY", dec!(100)), ("USD", dec!(2))]);
        let day = date(2024, 5, 1);
        rates.convert(&mixed, "JPY", day).unwrap_err();
        // Asking twice doesn't duplicate the requests.
        rates.convert(&mixed, "JPY", day).unwrap_err();
        let key = |from: &str| {
            Request::Rate(RateKey {
                from: from.to_string(),
                to: "JPY".to_string(),
                date: day,
            })
        };
        assert_eq!(vec![key("CHF"), key("USD")], rates.table().pending);

        let mut table = rates.table();
        table.pending.clear();
        table.rates.insert(
            RateKey {
                from: "CHF".to_string(),
                to: "JPY".to_string(),
                date: day,
            },
            Ok(dec!(170)),
        );
        table.rates.insert(
            RateKey {
                from: "USD".to_string(),
                to: "JPY".to_string(),
                date: day,
            },
            Ok(dec!(150)),
        );
        drop(table);
        assert_eq!(
            amount(&[("JPY", dec!(570))]),
            rates.convert(&mixed, "JPY", day).unwrap()
        );
    }

    #[test]
    fn convert_requests_unknown_commodity_first() {
        let rates = Rates::default();
        rates
            .convert(&AmountVal::default(), "JPY", date(2024, 5, 1))
            .unwrap_err();
        assert_eq!(
            vec![Request::Commodity("JPY".to_string())],
            rates.table().pending
        );
    }
}
