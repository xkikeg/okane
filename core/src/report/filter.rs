//! Posting filter written in [CEL](https://cel.dev/).
//!
//! A [`PostingFilter`] is evaluated once per posting, and the posting is
//! included in the report only when the expression returns `true`.
//!
//! The expression sees these variables:
//!
//! | Variable | Type | Description |
//! |---|---|---|
//! | `date` | `timestamp` | Date of the transaction, at 00:00 UTC. |
//! | `payee` | `string` | Payee of the posting (`; Payee:` override, or the transaction payee). |
//! | `state` | `string` | `"cleared"`, `"pending"` or `"uncleared"`. Falls back to the transaction state. |
//! | `account` | `string` | Account of the posting. |
//! | `amount` | `okane.Amount` | Amount of the posting, as written (not converted). |
//! | `tags` | `map<string, string>` | Tags of the transaction, overlaid by the posting's own tags. |
//! | `transaction`, `t` | `okane.Transaction` | The enclosing transaction: `date`, `payee`, `state`, `tags` and `postings`. |
//!
//! Each element of `transaction.postings` is an `okane.Posting`, with
//! `account`, `payee`, `state`, `amount` and `tags`, the last overlaid the
//! same way as the top-level `tags`. `transaction.tags` has the transaction's tags only,
//! including `apply tag`.
//!
//! A tag without value, such as `:trip:`, maps to `""`, so `"trip" in tags`
//! matches both `; :trip:` and `; trip: Kyoto`. Looking up a missing key is
//! an error, so use `"trip" in tags && tags["trip"] == "Kyoto"`, or the
//! optional syntax `tags[?"trip"].orValue("") == "Kyoto"`.
//!
//! Besides the CEL standard library, the strings extension (`lowerAscii()`,
//! `split()`, ...) is available.
//!
//! The `date("2024-01-31")` function builds a value comparable to `date`.
//!
//! `amount("100 JPY")` builds an amount. Amounts support `==`, `!=`, unary
//! `-`, and `<`, `<=`, `>`, `>=` as a partial order: comparing amounts whose
//! order depends on exchange rates, such as `100 JPY` and `1 USD`, is an
//! error. `amount("0")` has no commodity, so it compares with any amount.
//! Methods: `isZero()`, `abs()` and `commodities()` (sorted `list<string>`).
//!
//! `partial(amount)` lifts that error: when either side of a comparison is
//! wrapped, such as `partial(amount) < amount("100 JPY")`, a pair that can't
//! be ordered makes the comparison *unknown*. As with `NULL` in SQL,
//! `unknown || true` is `true`, `unknown && false` is `false`, and the
//! posting is rejected if the whole expression is unknown. `partial()` should
//! wrap the final amount, as in `partial(-amount)`: a partial amount only
//! compares.
//!
//! `convert(amount, "JPY")` converts an amount into the commodity, with the
//! rate as of the transaction date. `convert(amount, "JPY", date("2024-01-31"))`
//! takes the rate as of the given date instead. The result has the single
//! commodity, so it's always ordered against an amount of that commodity.
//! A commodity or a rate that isn't found is an error.
//! Note that CEL's `getMonth()` counts from 0 (January) and `getDate()`
//! from 1, so `date.getMonth() == 0` is January.
//!
//! # Evaluation
//!
//! The variables aren't materialized per posting: a [`VariableResolver`]
//! hands them out on lookup, borrowing the strings out of the report arena,
//! and `transaction` is a view on the processed [`Transaction`]. Its
//! `postings` list is built at most once per transaction, on first access.
//! `tags` is a view on the [`TagSet`] in the arena too.

mod amount;
mod convert;

use std::{
    cmp::Ordering,
    fmt,
    sync::{Arc, LazyLock, OnceLock},
};

use cel::{
    Context, Env, ExecutionError, Program, Value,
    common::{
        traits::{self, Container, Indexer, Iterable, Sizer},
        types::{self as cel_types, CelBool, CelInt, CelList, CelString, CelTimestamp, Type},
        value::{CowVal, Val},
    },
    context::VariableResolver,
    extensions,
};
use chrono::{DateTime, FixedOffset};
use jiff::civil::Date;

use crate::syntax::ClearState;

use amount::{AmountVal, CommodityNames};
use convert::{Rates, TxnRates};

use super::{
    context::ReportContext,
    price_db::PriceRepository,
    tag_set::TagSet,
    transaction::{Posting, Transaction},
};

/// Error on compiling or evaluating a [`PostingFilter`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FilterError {
    /// The expression is not valid CEL.
    #[error("failed to parse the filter expression:\n{0}")]
    Parse(String),
    /// The expression failed while being evaluated.
    #[error("failed to evaluate the filter expression: {0}")]
    Eval(String),
    /// The expression returned something other than a `bool`.
    #[error("filter expression must return bool, but got {0}")]
    NotBool(String),
}

/// Compiled CEL expression to select postings.
pub struct PostingFilter {
    source: String,
    program: Program,
    root: Context<'static, 'static>,
}

impl fmt::Debug for PostingFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PostingFilter")
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}

impl PostingFilter {
    /// Compiles the given CEL expression.
    pub fn new(source: &str) -> Result<Self, FilterError> {
        let program = ENV
            .compile(source)
            .map_err(|e| FilterError::Parse(e.to_string()))?;
        let mut root = Context::with_env(Arc::clone(&ENV));
        root.add_function("date", parse_date)
            .expect("date() must not conflict with the standard library");
        convert::register(&mut root);
        Ok(Self {
            source: source.to_string(),
            program,
            root,
        })
    }

    /// Returns the source expression.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Returns `true` if the posting at `index` of the transaction matches.
    // Kept out of line, so that the loops calling it stay tight when no
    // filter is given.
    #[inline(never)]
    pub(super) fn matches<'ctx>(
        &self,
        report_ctx: &ReportContext<'ctx>,
        price_repos: &mut PriceRepository<'ctx>,
        txn: &TxnScope<'_>,
        index: usize,
    ) -> Result<bool, FilterError> {
        let scope = PostingScope { txn, index };
        // Context is covariant over the lifetime of the values it holds.
        let root: &Context<'_, '_> = &self.root;
        let mut ctx = root.new_inner_scope();
        ctx.set_variable_resolver(&scope);
        let mut eval = || loop {
            let result = Value::resolve_val(self.program.expression(), &ctx);
            // convert() missed a rate. Even if the evaluation went on without
            // it, the outcome may differ once the rate is there.
            if !txn.rates.rates().resolve_pending(report_ctx, price_repos) {
                break result;
            }
        };
        let result = match eval() {
            Ok(result) => result,
            Err(e) if amount::is_unknown_comparison(&e) => {
                // CEL drops the left error when both sides of `||` or `&&`
                // fail, so a real error may hide behind the unknown. Resolve
                // the unknowns both ways to surface it.
                for ordering in [Ordering::Less, Ordering::Greater] {
                    if let Err(e) = amount::with_unknown_as(ordering, &mut eval) {
                        return Err(FilterError::Eval(e.to_string()));
                    }
                }
                // An unknown result rejects the posting, like NULL in SQL WHERE.
                return Ok(false);
            }
            Err(e) => return Err(FilterError::Eval(e.to_string())),
        };
        match result.downcast_ref::<CelBool>() {
            Some(b) => Ok(*b.inner()),
            None => Err(FilterError::NotBool(result.get_type().name().to_string())),
        }
    }
}

/// The CEL environment every filter is compiled in: the standard library
/// and the strings extension. It holds no per-filter state, so it's shared.
static ENV: LazyLock<Arc<Env>> = LazyLock::new(|| {
    let mut env = Env::stdlib();
    env.add_extension(extensions::strings)
        .expect("strings extension must not conflict with the standard library");
    amount::register(&mut env);
    Arc::new(env)
});

/// What the CEL views share through a query.
#[derive(Debug)]
pub(super) struct QueryScope<'a> {
    commodities: CommodityNames<'a>,
    rates: Rates,
}

impl<'a> QueryScope<'a> {
    pub(super) fn new(ctx: &ReportContext<'a>) -> Self {
        Self {
            commodities: CommodityNames::new(&ctx.commodities),
            rates: Rates::default(),
        }
    }
}

/// CEL view on a [`Transaction`], shared by all its postings.
///
/// It's the value of `transaction`, and cheap to build: the `postings` list
/// is only built when an expression looks it up.
#[derive(Debug)]
pub(super) struct TxnScope<'a> {
    commodities: CommodityNames<'a>,
    rates: TxnRates,
    txn: &'a Transaction<'a>,
    date: CelTimestamp,
    postings: OnceLock<CelList<'a>>,
}

impl<'a> TxnScope<'a> {
    pub(super) fn new(query: &QueryScope<'a>, txn: &'a Transaction<'a>) -> Self {
        Self {
            commodities: query.commodities.clone(),
            rates: TxnRates::new(&query.rates, txn.date),
            txn,
            date: CelTimestamp::from(midnight_utc(txn.date)),
            postings: OnceLock::new(),
        }
    }

    /// Whether this is the view on `txn`.
    pub(super) fn is_of(&self, txn: &Transaction<'_>) -> bool {
        std::ptr::addr_eq(self.txn, txn)
    }

    fn postings(&self) -> &CelList<'a> {
        self.postings.get_or_init(|| {
            let list: Vec<Box<dyn Val + 'a>> = self
                .txn
                .postings
                .iter()
                .map(|posting| {
                    Box::new(PostingVal(self.commodities.clone(), posting)) as Box<dyn Val + 'a>
                })
                .collect();
            CelList::from(list)
        })
    }
}

/// Resolves the variables of the posting at `index` of `txn`.
struct PostingScope<'s, 'a> {
    txn: &'s TxnScope<'a>,
    index: usize,
}

impl VariableResolver for PostingScope<'_, '_> {
    fn resolve<'b>(&'b self, variable: &str) -> Option<CowVal<'b, 'b>> {
        let posting = &self.txn.txn.postings[self.index];
        Some(match variable {
            "date" => CowVal::Borrowed(&self.txn.date),
            "transaction" | "t" => CowVal::Borrowed(self.txn),
            convert::RATES_VARIABLE => CowVal::Borrowed(&self.txn.rates),
            _ => posting_field(&self.txn.commodities, posting, variable)?,
        })
    }
}

/// Looks up the field of a posting shared by `p.<field>` and the top-level
/// variables.
fn posting_field<'b, 'v>(
    commodities: &CommodityNames<'v>,
    posting: &'v Posting<'v>,
    field: &str,
) -> Option<CowVal<'b, 'v>> {
    Some(match field {
        "amount" => CowVal::owned(AmountVal::new(commodities, &posting.amount)),
        "account" => CowVal::owned(CelString::from(posting.account.as_str())),
        "payee" => CowVal::owned(CelString::from(posting.payee())),
        "state" => CowVal::owned(state_value(posting.clear_state())),
        "tags" => CowVal::owned(TagsVal::new(posting.tags())),
        _ => return None,
    })
}

static TRANSACTION_TYPE: Type = Type::new_struct_type("okane.Transaction");
static POSTING_TYPE: Type = Type::new_struct_type("okane.Posting");

fn field_name(field: &dyn Val) -> Result<&str, ExecutionError> {
    field
        .downcast_ref::<CelString>()
        .map(CelString::inner)
        .ok_or_else(|| ExecutionError::UnexpectedType {
            got: field.get_type().name().to_string(),
            want: "string".to_string(),
        })
}

impl Indexer for TxnScope<'_> {
    fn get<'b, 'v>(&'b self, field: &dyn Val) -> Result<CowVal<'b, 'v>, ExecutionError>
    where
        Self: 'v,
    {
        Ok(match field_name(field)? {
            "date" => CowVal::Borrowed(&self.date),
            "payee" => CowVal::owned(CelString::from(self.txn.payee())),
            "state" => CowVal::owned(state_value(self.txn.clear_state())),
            "tags" => CowVal::owned(TagsVal::new(self.txn.tags())),
            "postings" => CowVal::Borrowed(self.postings()),
            other => return Err(ExecutionError::no_such_key(other)),
        })
    }

    fn steal<'v>(self: Box<Self>, field: &dyn Val) -> Result<Box<dyn Val + 'v>, ExecutionError>
    where
        Self: 'v,
    {
        self.get(field).map(CowVal::into_owned)
    }
}

impl Val for TxnScope<'_> {
    fn get_type(&self) -> &Type {
        &TRANSACTION_TYPE
    }

    fn cel_type() -> &'static Type {
        &TRANSACTION_TYPE
    }

    fn as_indexer<'b, 'v>(&'b self) -> Option<&'b (dyn Indexer + 'v)>
    where
        Self: 'v,
    {
        Some(self)
    }

    fn clone_as_boxed<'v>(&self) -> Box<dyn Val + 'v>
    where
        Self: 'v,
    {
        Box::new(TxnScope {
            commodities: self.commodities.clone(),
            rates: self.rates.clone(),
            txn: self.txn,
            date: self.date.clone(),
            postings: self.postings.clone(),
        })
    }
}

/// CEL view on a [`Posting`]: an element of `transaction.postings`.
#[derive(Debug, Clone)]
struct PostingVal<'a>(CommodityNames<'a>, &'a Posting<'a>);

impl Indexer for PostingVal<'_> {
    fn get<'b, 'v>(&'b self, field: &dyn Val) -> Result<CowVal<'b, 'v>, ExecutionError>
    where
        Self: 'v,
    {
        let name = field_name(field)?;
        posting_field(&self.0, self.1, name).ok_or_else(|| ExecutionError::no_such_key(name))
    }

    fn steal<'v>(self: Box<Self>, field: &dyn Val) -> Result<Box<dyn Val + 'v>, ExecutionError>
    where
        Self: 'v,
    {
        self.get(field).map(CowVal::into_owned)
    }
}

impl Val for PostingVal<'_> {
    fn get_type(&self) -> &Type {
        &POSTING_TYPE
    }

    fn cel_type() -> &'static Type {
        &POSTING_TYPE
    }

    fn as_indexer<'b, 'v>(&'b self) -> Option<&'b (dyn Indexer + 'v)>
    where
        Self: 'v,
    {
        Some(self)
    }

    fn clone_as_boxed<'v>(&self) -> Box<dyn Val + 'v>
    where
        Self: 'v,
    {
        Box::new(self.clone())
    }
}

/// CEL `map<string, string>` view on a [`TagSet`]. A tag without value maps
/// to `""`.
///
/// Lookups go to the set in the arena; only iterating over the keys, as
/// `tags.exists(k, ...)` does, builds them as CEL values.
#[derive(Debug)]
struct TagsVal<'a> {
    tags: TagSet<'a>,
    keys: OnceLock<Vec<CelString<'a>>>,
}

impl<'a> TagsVal<'a> {
    fn new(tags: TagSet<'a>) -> Self {
        Self {
            tags,
            keys: OnceLock::new(),
        }
    }

    fn lookup(&self, key: &dyn Val) -> Result<Option<&'a str>, ExecutionError> {
        let key =
            key.downcast_ref::<CelString>()
                .ok_or_else(|| ExecutionError::UnexpectedType {
                    got: key.get_type().name().to_string(),
                    want: "string".to_string(),
                })?;
        Ok(self
            .tags
            .get_str(key.inner())
            .map(|entry| entry.value.unwrap_or("")))
    }
}

impl Indexer for TagsVal<'_> {
    fn get<'b, 'v>(&'b self, key: &dyn Val) -> Result<CowVal<'b, 'v>, ExecutionError>
    where
        Self: 'v,
    {
        match self.lookup(key)? {
            Some(value) => Ok(CowVal::owned(CelString::from(value))),
            None => Err(ExecutionError::no_such_key(
                key.downcast_ref::<CelString>().map_or("", CelString::inner),
            )),
        }
    }

    fn steal<'v>(self: Box<Self>, key: &dyn Val) -> Result<Box<dyn Val + 'v>, ExecutionError>
    where
        Self: 'v,
    {
        self.get(key).map(CowVal::into_owned)
    }
}

impl Container for TagsVal<'_> {
    fn contains(&self, key: &dyn Val) -> Result<bool, ExecutionError> {
        self.lookup(key).map(|value| value.is_some())
    }
}

impl Sizer for TagsVal<'_> {
    fn size(&self) -> CelInt {
        (self.tags.len() as i64).into()
    }
}

impl Iterable for TagsVal<'_> {
    fn iter<'b, 'v>(&'b self) -> Box<dyn traits::Iterator<'b, 'v> + 'b>
    where
        Self: 'v,
    {
        let keys = self.keys.get_or_init(|| {
            self.tags
                .iter()
                .map(|entry| CelString::from(entry.key.as_str()))
                .collect()
        });
        Box::new(KeyIter(keys.iter()))
    }
}

struct KeyIter<'b, 'a>(std::slice::Iter<'b, CelString<'a>>);

impl<'b, 'a: 'v, 'v> traits::Iterator<'b, 'v> for KeyIter<'b, 'a> {
    fn next(&mut self) -> Option<&'b (dyn Val + 'v)> {
        self.0.next().map(|key| key as &(dyn Val + 'v))
    }
}

impl Val for TagsVal<'_> {
    fn get_type(&self) -> &Type {
        &cel_types::MAP_TYPE
    }

    fn cel_type() -> &'static Type {
        &cel_types::MAP_TYPE
    }

    fn as_container(&self) -> Option<&dyn Container> {
        Some(self)
    }

    fn as_indexer<'b, 'v>(&'b self) -> Option<&'b (dyn Indexer + 'v)>
    where
        Self: 'v,
    {
        Some(self)
    }

    fn as_iterable<'b, 'v>(&'b self) -> Option<&'b (dyn Iterable + 'v)>
    where
        Self: 'v,
    {
        Some(self)
    }

    fn as_sizer(&self) -> Option<&dyn Sizer> {
        Some(self)
    }

    fn clone_as_boxed<'v>(&self) -> Box<dyn Val + 'v>
    where
        Self: 'v,
    {
        Box::new(TagsVal::new(self.tags))
    }
}

/// Date of a CEL timestamp, in its own offset: the inverse of [`midnight_utc`].
fn timestamp_date(timestamp: &DateTime<FixedOffset>) -> Result<Date, jiff::Error> {
    use chrono::Datelike;
    let date = timestamp.date_naive();
    // Out-of-range values fail in Date::new.
    Date::new(
        i16::try_from(date.year()).unwrap_or(i16::MAX),
        // month() and day() are at most 12 and 31.
        date.month() as i8,
        date.day() as i8,
    )
}

/// Converts the date into a CEL timestamp, which is a chrono type.
fn midnight_utc(date: Date) -> DateTime<FixedOffset> {
    chrono::NaiveDate::from_ymd_opt(
        date.year().into(),
        date.month().unsigned_abs().into(),
        date.day().unsigned_abs().into(),
    )
    .expect("every jiff date must be in the range of chrono")
    .and_time(chrono::NaiveTime::MIN)
    .and_utc()
    .fixed_offset()
}

fn state_value(state: ClearState) -> CelString<'static> {
    CelString::from(match state {
        ClearState::Uncleared => "uncleared",
        ClearState::Cleared => "cleared",
        ClearState::Pending => "pending",
    })
}

/// `date(string)` function: parses `YYYY-MM-DD` into a timestamp at 00:00 UTC.
fn parse_date(s: Arc<String>) -> Result<DateTime<FixedOffset>, ExecutionError> {
    jiff::fmt::strtime::parse("%Y-%m-%d", s.as_str())
        .and_then(|tm| tm.to_date())
        .map(midnight_utc)
        .map_err(|e| ExecutionError::function_error("date", format!("invalid date {s:?}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    use assert_matches::assert_matches;
    use bumpalo::Bump;
    use indoc::indoc;
    use maplit::hashmap;
    use pretty_assertions::assert_eq;

    use crate::{
        load,
        report::{ProcessOptions, ReportContext, process},
    };

    fn eval_all(input: &str, expr: &str) -> Result<Vec<(String, String)>, FilterError> {
        let path = PathBuf::from("path/to/file.ledger");
        let fake = hashmap! { path.clone() => input.as_bytes().to_vec() };
        let loader: load::Loader<load::FakeFileSystem> = load::Loader::new(path, fake.into());
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let mut ledger = process(&mut ctx, loader, &ProcessOptions::default()).unwrap();
        let filter = PostingFilter::new(expr)?;
        let query = QueryScope::new(&ctx);
        let mut got = Vec::new();
        for txn in &ledger.transactions {
            let scope = TxnScope::new(&query, txn);
            for (i, posting) in txn.postings.iter().enumerate() {
                if filter.matches(&ctx, &mut ledger.price_repos, &scope, i)? {
                    got.push((
                        posting.payee().to_string(),
                        posting.account.as_str().to_string(),
                    ));
                }
            }
        }
        Ok(got)
    }

    const INPUT: &str = indoc! {"
        2024/01/05 * Grocery
            Expenses:Food              10 CHF
            Assets:Bank

        2024/02/10 ! Train
            Expenses:Travel            20 CHF
            * Assets:Cash

        2024/03/15 Salary
            Assets:Bank              1000 CHF  ; Payee: Employer
            Income:Salary
    "};

    fn pair(payee: &str, account: &str) -> (String, String) {
        (payee.to_string(), account.to_string())
    }

    #[test]
    fn filter_by_date() {
        assert_eq!(
            eval_all(
                INPUT,
                r#"date >= date("2024-02-01") && date < date("2024-03-01")"#
            )
            .unwrap(),
            vec![
                pair("Train", "Expenses:Travel"),
                pair("Train", "Assets:Cash")
            ]
        );
    }

    #[test]
    fn filter_by_date_accessor() {
        assert_eq!(
            eval_all(INPUT, "date.getMonth() == 2").unwrap(),
            vec![
                pair("Employer", "Assets:Bank"),
                pair("Salary", "Income:Salary")
            ]
        );
    }

    #[test]
    fn filter_by_payee() {
        assert_eq!(
            eval_all(INPUT, r#"payee == "Employer""#).unwrap(),
            vec![pair("Employer", "Assets:Bank")]
        );
        assert_eq!(
            eval_all(INPUT, r#"t.payee == "Salary""#).unwrap(),
            vec![
                pair("Employer", "Assets:Bank"),
                pair("Salary", "Income:Salary")
            ]
        );
    }

    #[test]
    fn filter_by_state() {
        // Assets:Cash is marked cleared, overriding the pending transaction.
        assert_eq!(
            eval_all(INPUT, r#"state == "cleared""#).unwrap(),
            vec![
                pair("Grocery", "Expenses:Food"),
                pair("Grocery", "Assets:Bank"),
                pair("Train", "Assets:Cash"),
            ]
        );
        assert_eq!(
            eval_all(INPUT, r#"transaction.state == "pending""#).unwrap(),
            vec![
                pair("Train", "Expenses:Travel"),
                pair("Train", "Assets:Cash")
            ]
        );
    }

    #[test]
    fn filter_by_account() {
        assert_eq!(
            eval_all(INPUT, r#"account.startsWith("Expenses:")"#).unwrap(),
            vec![
                pair("Grocery", "Expenses:Food"),
                pair("Train", "Expenses:Travel")
            ]
        );
    }

    #[test]
    fn filter_by_other_postings() {
        assert_eq!(
            eval_all(
                INPUT,
                r#"account == "Assets:Bank" && t.postings.exists(p, p.account.matches("^Expenses"))"#
            )
            .unwrap(),
            vec![pair("Grocery", "Assets:Bank")]
        );
    }

    #[test]
    fn filter_with_strings_extension() {
        assert_eq!(
            eval_all(
                INPUT,
                r#"payee.lowerAscii() == "grocery" && account == "Assets:Bank""#
            )
            .unwrap(),
            vec![pair("Grocery", "Assets:Bank")]
        );
    }

    const TAGGED: &str = indoc! {"
        apply tag trip: Kyoto

        2024/04/01 Hotel
            ; :business:
            Expenses:Travel           100 CHF  ; trip: Osaka
            Expenses:Food              20 CHF  ; :snack:
            Assets:Bank

        end apply tag

        2024/04/05 Home
            Expenses:Food              30 CHF
            Assets:Bank
    "};

    #[test]
    fn missing_tag_is_error() {
        assert_matches!(
            eval_all(TAGGED, r#"tags["trip"] == "Kyoto""#),
            Err(FilterError::Eval(_))
        );
    }

    #[test]
    fn filter_by_tag_presence() {
        // `:business:` is on the transaction, so every posting sees it.
        assert_eq!(
            eval_all(TAGGED, r#""business" in tags"#).unwrap(),
            vec![
                pair("Hotel", "Expenses:Travel"),
                pair("Hotel", "Expenses:Food"),
                pair("Hotel", "Assets:Bank"),
            ]
        );
        assert_eq!(
            eval_all(TAGGED, r#""snack" in tags"#).unwrap(),
            vec![pair("Hotel", "Expenses:Food")]
        );
        // A tag without value maps to "".
        assert_eq!(
            eval_all(TAGGED, r#"tags[?"snack"] == optional.of("")"#).unwrap(),
            vec![pair("Hotel", "Expenses:Food")]
        );
    }

    #[test]
    fn filter_by_tag_value_overlaid_by_posting() {
        // apply tag gives trip: Kyoto; the travel posting overrides it.
        assert_eq!(
            eval_all(TAGGED, r#"tags[?"trip"].orValue("") == "Kyoto""#).unwrap(),
            vec![pair("Hotel", "Expenses:Food"), pair("Hotel", "Assets:Bank")]
        );
        assert_eq!(
            eval_all(TAGGED, r#""trip" in tags && tags["trip"] == "Osaka""#).unwrap(),
            vec![pair("Hotel", "Expenses:Travel")]
        );
    }

    #[test]
    fn filter_by_transaction_tags() {
        // transaction.tags is not overlaid.
        assert_eq!(
            eval_all(
                TAGGED,
                r#"account == "Assets:Bank" && t.tags[?"trip"] == optional.of("Kyoto")"#
            )
            .unwrap(),
            vec![pair("Hotel", "Assets:Bank")]
        );
        assert_eq!(
            eval_all(
                TAGGED,
                r#"account == "Assets:Bank" && t.postings.exists(p, "snack" in p.tags)"#
            )
            .unwrap(),
            vec![pair("Hotel", "Assets:Bank")]
        );
    }

    #[test]
    fn tags_as_map() {
        assert_eq!(
            eval_all(
                TAGGED,
                r#"size(tags) == 3 && tags.exists(k, k == "snack") && tags.all(k, k != "")"#
            )
            .unwrap(),
            vec![pair("Hotel", "Expenses:Food")]
        );
        assert_eq!(
            eval_all(TAGGED, r#"size(t.tags) == 0 && account == "Assets:Bank""#).unwrap(),
            vec![pair("Home", "Assets:Bank")]
        );
        assert_matches!(eval_all(TAGGED, "1 in tags"), Err(FilterError::Eval(_)));
    }

    const MULTI: &str = indoc! {"
        2024/05/01 Exchange
            Assets:JPY              10,000 JPY
            Assets:USD                 -70 USD

        2024/05/02 Coffee
            Expenses:Food              500 JPY
            Assets:JPY

        2024/05/03 Book
            Expenses:Book               20 USD
            Assets:USD
    "};

    #[test]
    fn filter_by_amount_same_commodity() {
        assert_eq!(
            eval_all(
                MULTI,
                r#""JPY" in amount.commodities() && amount >= amount("1,000 JPY")"#
            )
            .unwrap(),
            vec![pair("Exchange", "Assets:JPY")]
        );
        assert_eq!(
            // Equality never fails, even between different commodities.
            eval_all(MULTI, r#"amount == amount("-500 JPY")"#).unwrap(),
            vec![pair("Coffee", "Assets:JPY")]
        );
    }

    #[test]
    fn filter_by_amount_against_zero() {
        // Zero has no commodity, so it is comparable with every amount.
        assert_eq!(
            eval_all(
                MULTI,
                r#"account.startsWith("Assets:") && amount < amount("0")"#
            )
            .unwrap(),
            vec![
                pair("Exchange", "Assets:USD"),
                pair("Coffee", "Assets:JPY"),
                pair("Book", "Assets:USD"),
            ]
        );
    }

    #[test]
    fn filter_by_amount_abs_and_negate() {
        assert_eq!(
            eval_all(MULTI, r#"-amount == amount("70 USD")"#).unwrap(),
            vec![pair("Exchange", "Assets:USD")]
        );
        assert_eq!(
            eval_all(
                MULTI,
                r#""USD" in amount.commodities() && amount.abs() >= amount("50 USD")"#
            )
            .unwrap(),
            vec![pair("Exchange", "Assets:USD")]
        );
    }

    #[test]
    fn filter_by_other_posting_amount() {
        assert_eq!(
            eval_all(
                MULTI,
                r#"account == "Assets:USD" && t.postings.exists(p, p.account.startsWith("Expenses:") && p.amount > amount("10 USD"))"#
            )
            .unwrap(),
            vec![pair("Book", "Assets:USD")]
        );
    }

    #[test]
    fn amount_different_commodities_not_comparable() {
        let err = eval_all(MULTI, r#"amount > amount("1 USD")"#).unwrap_err();
        assert_matches!(err, FilterError::Eval(msg) if msg.contains("without exchange rates"));
    }

    #[test]
    fn partial_amount_rejects_unordered() {
        // The USD postings are unordered against JPY, and so rejected,
        // whichever side is partial and whichever way it's compared.
        for expr in [
            r#"partial(amount) < amount("1,000 JPY")"#,
            r#"amount < partial(amount("1,000 JPY"))"#,
            r#"partial(amount("1,000 JPY")) > partial(amount)"#,
        ] {
            assert_eq!(
                eval_all(MULTI, expr).unwrap(),
                vec![
                    pair("Exchange", "Assets:USD"),
                    pair("Coffee", "Expenses:Food"),
                    pair("Coffee", "Assets:JPY"),
                    pair("Book", "Assets:USD"),
                ],
                "{expr}"
            );
        }
        assert_eq!(
            eval_all(MULTI, r#"partial(amount) >= amount("1,000 JPY")"#).unwrap(),
            vec![pair("Exchange", "Assets:JPY")]
        );
    }

    #[test]
    fn partial_amount_unknown_follows_three_valued_logic() {
        // Negating unknown is still unknown.
        assert_eq!(
            eval_all(MULTI, r#"!(partial(amount) >= amount("1,000 JPY"))"#).unwrap(),
            vec![
                pair("Exchange", "Assets:USD"),
                pair("Coffee", "Expenses:Food"),
                pair("Coffee", "Assets:JPY"),
                pair("Book", "Assets:USD"),
            ]
        );
        // The other operand decides when it can.
        assert_eq!(
            eval_all(
                MULTI,
                r#"partial(amount) >= amount("1,000 JPY") || account == "Expenses:Book""#
            )
            .unwrap(),
            vec![
                pair("Exchange", "Assets:JPY"),
                pair("Book", "Expenses:Book")
            ]
        );
        assert_eq!(
            eval_all(
                MULTI,
                r#"account == "Expenses:Book" || partial(amount) >= amount("1,000 JPY")"#
            )
            .unwrap(),
            vec![
                pair("Exchange", "Assets:JPY"),
                pair("Book", "Expenses:Book")
            ]
        );
    }

    #[test]
    fn partial_amount_equals_amount() {
        assert_eq!(
            eval_all(MULTI, r#"partial(amount) == amount("20 USD")"#).unwrap(),
            vec![pair("Book", "Expenses:Book")]
        );
    }

    const PRICED: &str = indoc! {"
        commodity JPY
            alias Yen

        2024/05/01 Rate
            Equity:Rate                  0 USD @ 150 JPY
            Equity:Rate                  0 JPY

        2024/06/01 Rate
            Equity:Rate                  0 USD @ 160 JPY
            Equity:Rate                  0 JPY

        2024/05/10 Book
            Expenses:Book               20 USD
            Assets:USD

        2024/05/20 Coffee
            Expenses:Food              500 JPY
            Assets:JPY

        2024/06/10 Hotel
            Expenses:Travel             20 USD
            Assets:USD
    "};

    #[test]
    fn convert_uses_transaction_date() {
        // 20 USD is 3,000 JPY in May, and 3,200 JPY in June.
        assert_eq!(
            eval_all(PRICED, r#"convert(amount, "JPY") > amount("3,100 JPY")"#).unwrap(),
            vec![pair("Hotel", "Expenses:Travel")]
        );
        assert_eq!(
            eval_all(PRICED, r#"convert(amount, "JPY") == amount("3,000 JPY")"#).unwrap(),
            vec![pair("Book", "Expenses:Book")]
        );
    }

    #[test]
    fn convert_takes_date() {
        assert_eq!(
            eval_all(
                PRICED,
                r#"convert(amount, "JPY", date("2024-06-30")) == amount("3,200 JPY")"#
            )
            .unwrap(),
            vec![
                pair("Book", "Expenses:Book"),
                pair("Hotel", "Expenses:Travel")
            ]
        );
    }

    #[test]
    fn convert_keeps_amount_in_target_commodity() {
        assert_eq!(
            eval_all(PRICED, r#"convert(amount, "JPY") == amount("500 JPY")"#).unwrap(),
            vec![pair("Coffee", "Expenses:Food")]
        );
    }

    #[test]
    fn convert_other_posting_amount() {
        assert_eq!(
            eval_all(
                PRICED,
                r#"account.startsWith("Assets:") && t.postings.exists(p, convert(p.amount, "JPY") >= amount("3,200 JPY"))"#
            )
            .unwrap(),
            vec![pair("Hotel", "Assets:USD")]
        );
    }

    #[test]
    fn convert_resolves_rate_skipped_by_logical_operator() {
        // For Hotel, the right side is unknown, which hides that the left
        // side lacked its rate. The left side must still get it and decide.
        assert_eq!(
            eval_all(
                PRICED,
                r#"convert(amount, "JPY") > amount("3,100 JPY") || partial(amount) > amount("100 JPY")"#
            )
            .unwrap(),
            vec![
                pair("Coffee", "Expenses:Food"),
                pair("Hotel", "Expenses:Travel")
            ]
        );
    }

    #[test]
    fn convert_fails_without_rate() {
        // No rate before the first price.
        let err = eval_all(
            PRICED,
            r#"convert(amount, "JPY", date("2024-01-01")) > amount("0")"#,
        )
        .unwrap_err();
        assert_matches!(err, FilterError::Eval(msg) if msg.contains("not found"));
        let err = eval_all(PRICED, r#"convert(amount, "EUR") > amount("0")"#).unwrap_err();
        assert_matches!(err, FilterError::Eval(msg) if msg.contains("commodity EUR not found"));
    }

    #[test]
    fn convert_rejects_wrong_arguments() {
        for expr in [
            r#"convert(amount) == amount("0")"#,
            r#"convert(amount, "JPY", date, 1) == amount("0")"#,
            r#"convert("1 USD", "JPY") == amount("0")"#,
            r#"convert(amount, 1) == amount("0")"#,
            r#"convert(amount, "JPY", "2024-06-30") == amount("0")"#,
        ] {
            assert_matches!(eval_all(PRICED, expr), Err(FilterError::Eval(_)), "{expr}");
        }
    }

    #[test]
    fn convert_reports_argument_count() {
        assert_matches!(
            eval_all(PRICED, r#"convert(amount) == amount("0")"#),
            Err(FilterError::Eval(msg)) if msg.contains("expected 2 or 3 arguments, got 1")
        );
    }

    #[test]
    fn convert_checks_commodity_of_zero_amount() {
        // Nothing to convert, yet the commodity must exist, as with `-X`.
        assert_matches!(
            eval_all(PRICED, r#"convert(amount("0"), "EUR") == amount("0")"#),
            Err(FilterError::Eval(msg)) if msg.contains("commodity EUR not found")
        );
        assert_eq!(
            eval_all(
                PRICED,
                r#"account == "Expenses:Food" && convert(amount("0"), "JPY") == amount("0")"#
            )
            .unwrap(),
            vec![pair("Coffee", "Expenses:Food")]
        );
    }

    #[test]
    fn convert_resolves_commodity_alias() {
        // The result is in the canonical commodity, as the amounts are.
        assert_eq!(
            eval_all(PRICED, r#"convert(amount, "Yen") == amount("500 JPY")"#).unwrap(),
            vec![pair("Coffee", "Expenses:Food")]
        );
    }

    #[test]
    fn amount_invalid_literal() {
        assert_matches!(
            eval_all(MULTI, r#"amount > amount("100")"#),
            Err(FilterError::Eval(_))
        );
    }

    #[test]
    fn partial_amount_unknown_does_not_hide_error() {
        // Every amount is unordered against EUR. CEL keeps only the right
        // error of `||` and `&&`, which is the unknown here, yet the
        // undeclared variable on the left must still be reported.
        for expr in [
            r#"no_such_var || partial(amount.abs()) > amount("1 EUR")"#,
            r#"no_such_var && partial(amount.abs()) > amount("1 EUR")"#,
            r#"t.postings.exists(p, p.no_such_field == "" || partial(p.amount.abs()) > amount("1 EUR"))"#,
        ] {
            assert_matches!(
                eval_all(MULTI, expr),
                Err(FilterError::Eval(msg)) if msg.contains("no_such_"),
                "{expr}"
            );
        }
        assert_eq!(
            eval_all(MULTI, r#"partial(amount.abs()) > amount("1 EUR")"#).unwrap(),
            vec![]
        );
    }

    #[test]
    fn amount_is_not_bool() {
        assert_eq!(
            eval_all(MULTI, "amount"),
            Err(FilterError::NotBool("okane.Amount".to_string()))
        );
        assert_eq!(
            eval_all(MULTI, "partial(amount)"),
            Err(FilterError::NotBool("okane.PartialAmount".to_string()))
        );
    }

    #[test]
    fn invalid_syntax() {
        assert_matches!(PostingFilter::new("payee =="), Err(FilterError::Parse(_)));
    }

    #[test]
    fn non_bool_result() {
        assert_eq!(
            eval_all(INPUT, "payee"),
            Err(FilterError::NotBool("string".to_string()))
        );
        assert_eq!(
            eval_all(INPUT, "t"),
            Err(FilterError::NotBool("okane.Transaction".to_string()))
        );
    }

    #[test]
    fn transaction_fields() {
        assert_eq!(
            eval_all(
                INPUT,
                r#"has(t.payee) && !has(t.nothing) && size(t.postings) == 2 && t.date == date && t.postings[0].account.startsWith("Expenses:") && t.postings.all(p, has(p.state))"#
            )
            .unwrap()
            .len(),
            // Every posting but those of Salary, whose first posting is Assets:Bank.
            4
        );
        assert_matches!(eval_all(INPUT, "t.nothing == 1"), Err(FilterError::Eval(_)));
    }

    #[test]
    fn unknown_variable() {
        assert_matches!(eval_all(INPUT, "amount > 0"), Err(FilterError::Eval(_)));
    }

    #[test]
    fn invalid_date() {
        assert_matches!(
            eval_all(INPUT, r#"date > date("2024/01/01")"#),
            Err(FilterError::Eval(_))
        );
    }
}
