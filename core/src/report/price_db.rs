//! Provides [PriceRepository], which can compute the commodity (currency) conversion.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use rust_decimal::Decimal;

use crate::load;
use crate::parse;
use crate::report::commodity::{CommodityMap, CommodityTag, OwnedCommodity};

use super::context::ReportContext;
use super::eval::{Amount, SingleAmount};

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("failed to load price DB file {0}")]
    IO(PathBuf, #[source] std::io::Error),
    #[error("failed to parse price DB file {0}")]
    Parse(PathBuf, #[source] parse::ParseError),
    #[error("invalid price in price DB file {0} at line {1}")]
    InvalidPrice(PathBuf, usize, #[source] InvalidPriceError),
}

/// Error on a price which cannot be registered.
#[derive(Debug, PartialEq, Eq, Clone, Copy, thiserror::Error)]
pub enum InvalidPriceError {
    #[error("price must be positive")]
    NotPositive,
    #[error("price must be between different commodities")]
    SameCommodity,
}

/// Source of the price information.
/// In the DB, latter one (larger one as Ord) has priority,
/// and if you have events with higher priority,
/// lower priority events are discarded.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(super) enum PriceSource {
    Ledger,
    PriceDB,
}

#[derive(Debug)]
struct Entry(PriceSource, Vec<(Date, Decimal)>);

/// Builder of [`PriceRepository`].
#[derive(Debug, Default)]
pub(super) struct PriceRepositoryBuilder<'ctx> {
    records: HashMap<CommodityTag<'ctx>, HashMap<CommodityTag<'ctx>, Entry>>,
}

/// Event of commodity price.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct PriceEvent<'ctx> {
    pub date: Date,
    pub price_x: SingleAmount<'ctx>,
    pub price_y: SingleAmount<'ctx>,
}

#[cfg(test)]
impl<'ctx> PriceEvent<'ctx> {
    fn sort_key(&self) -> (Date, usize, usize) {
        let PriceEvent {
            date,
            price_x:
                SingleAmount {
                    value: _,
                    commodity: commodity_x,
                },
            price_y:
                SingleAmount {
                    value: _,
                    commodity: commodity_y,
                },
        } = self;
        (*date, commodity_x.as_index(), commodity_y.as_index())
    }
}

impl<'ctx> PriceRepositoryBuilder<'ctx> {
    /// Registers the price, both `x` in `y` and `y` in `x`.
    /// Both values must be positive, and commodities must be different.
    pub fn insert_price(
        &mut self,
        source: PriceSource,
        event: PriceEvent<'ctx>,
    ) -> Result<(), InvalidPriceError> {
        if event.price_x.commodity == event.price_y.commodity {
            return Err(InvalidPriceError::SameCommodity);
        }
        let is_positive = |x: &SingleAmount| x.value.is_sign_positive() && !x.value.is_zero();
        if !is_positive(&event.price_x) || !is_positive(&event.price_y) {
            return Err(InvalidPriceError::NotPositive);
        }
        self.insert_impl(source, event.date, event.price_x, event.price_y);
        self.insert_impl(source, event.date, event.price_y, event.price_x);
        Ok(())
    }

    fn insert_impl(
        &mut self,
        source: PriceSource,
        date: Date,
        price_of: SingleAmount<'ctx>,
        price_with: SingleAmount<'ctx>,
    ) {
        let Entry(stored_source, entries): &mut _ = self
            .records
            .entry(price_with.commodity)
            .or_default()
            .entry(price_of.commodity)
            .or_insert(Entry(PriceSource::Ledger, Vec::new()));
        if *stored_source < source {
            *stored_source = source;
            entries.clear();
        }
        // price_of: x X
        // price_with: y Y
        //
        // typical use: price_of: 1 X
        // then records[Y][X] == y (/ 1)
        entries.push((date, price_with.value / price_of.value));
    }

    /// Loads PriceDB information from the given file.
    pub fn load_price_db<F: load::FileSystem>(
        &mut self,
        ctx: &mut ReportContext<'ctx>,
        filesystem: &F,
        path: &Path,
    ) -> Result<(), LoadError> {
        // Even though price db can be up to a few megabytes,
        // still it's much easier to load everything into memory.
        let content = filesystem
            .file_content_utf8(path)
            .map_err(|e| LoadError::IO(path.to_owned(), e))?;
        for entry in parse::price::parse_price_db(&parse::ParseOptions::default(), &content) {
            let (parsed, entry) = entry.map_err(|e| LoadError::Parse(path.to_owned(), e))?;
            // we cannot skip commodities which doesn't appear in Ledger source,
            // as the price might be computed via indirect relationship.
            // For example, if we have only AUD and JPY in Ledger,
            // price DB might expose AUD/EUR EUR/CHF CHF/JPY conversion.
            let target = ctx.commodities.ensure(entry.target.as_ref());
            let rate: SingleAmount<'ctx> = SingleAmount::from_value(
                ctx.commodities.ensure(&entry.rate.commodity),
                entry.rate.value.value,
            );
            self.insert_price(
                PriceSource::PriceDB,
                PriceEvent {
                    price_x: SingleAmount::from_value(target, Decimal::ONE),
                    price_y: rate,
                    date: entry.datetime.date(),
                },
            )
            .map_err(|e| {
                LoadError::InvalidPrice(path.to_owned(), parsed.compute_line_start(), e)
            })?;
        }
        Ok(())
    }

    /// Returns iterator of [`PriceEvent`] in unspecified order.
    #[cfg(test)]
    pub fn iter_events(&self) -> impl Iterator<Item = (PriceSource, PriceEvent<'ctx>)> {
        self.records.iter().flat_map(|(price_with, v)| {
            v.iter().flat_map(|(price_of, Entry(source, v))| {
                v.iter().map(|(date, rate)| {
                    (
                        *source,
                        PriceEvent {
                            price_x: SingleAmount::from_value(*price_of, Decimal::ONE),
                            price_y: SingleAmount::from_value(*price_with, *rate),
                            date: *date,
                        },
                    )
                })
            })
        })
    }

    #[cfg(test)]
    pub fn to_events(&self) -> Vec<PriceEvent<'ctx>> {
        let mut ret: Vec<PriceEvent<'ctx>> =
            self.iter_events().map(|(_source, event)| event).collect();
        ret.sort_by_key(|x| x.sort_key());
        ret
    }

    pub fn build(self) -> PriceRepository<'ctx> {
        PriceRepository::new(self.build_naive())
    }

    fn build_naive(mut self) -> NaivePriceRepository<'ctx> {
        self.records
            .values_mut()
            .for_each(|x| x.values_mut().for_each(|x| x.1.sort()));
        NaivePriceRepository {
            records: self.records,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConversionError {
    #[error("commodity rate {0} into {1} at {2} not found")]
    RateNotFound(OwnedCommodity, OwnedCommodity, Date),
}

/// Converts the given amount into the specified commodity.
pub fn convert_amount<'ctx>(
    ctx: &ReportContext<'ctx>,
    price_repos: &mut PriceRepository<'ctx>,
    amount: &Amount<'ctx>,
    commodity_with: CommodityTag<'ctx>,
    date: Date,
) -> Result<Amount<'ctx>, ConversionError> {
    let mut result = Amount::zero();
    for v in amount.iter() {
        result += price_repos.convert_single(ctx, v, commodity_with, date)?;
    }
    Ok(result)
}

/// Repository which user can query the conversion rate with.
#[derive(Debug)]
pub struct PriceRepository<'ctx> {
    inner: NaivePriceRepository<'ctx>,
    // BTreeMap could be used if cursor support is ready.
    // Then, we can avoid computing rates over and over if no rate update happens.
    cache: HashMap<(CommodityTag<'ctx>, Date), CommodityMap<WithDistance<Decimal>>>,
}

impl<'ctx> PriceRepository<'ctx> {
    fn new(inner: NaivePriceRepository<'ctx>) -> Self {
        Self {
            inner,
            cache: HashMap::new(),
        }
    }

    /// Converts the given `value` into the `commodity_with`.
    /// If the given value has already the `commodity_with`,
    /// returns `Ok(value)` as-is.
    pub fn convert_single(
        &mut self,
        ctx: &ReportContext<'ctx>,
        value: SingleAmount<'ctx>,
        commodity_with: CommodityTag<'ctx>,
        date: Date,
    ) -> Result<SingleAmount<'ctx>, ConversionError> {
        if value.commodity == commodity_with {
            return Ok(value);
        }
        let rate = self
            .cache
            .entry((commodity_with, date))
            .or_insert_with(|| self.inner.compute_price_table(ctx, commodity_with, date))
            .get(value.commodity);
        match rate {
            Some(WithDistance(_, rate)) => {
                Ok(SingleAmount::from_value(commodity_with, value.value * rate))
            }
            None => Err(ConversionError::RateNotFound(
                value.commodity.to_owned_lossy(&ctx.commodities),
                commodity_with.to_owned_lossy(&ctx.commodities),
                date,
            )),
        }
    }
}

#[derive(Debug)]
struct NaivePriceRepository<'ctx> {
    // from comodity -> to commodity -> date -> price.
    // e.g. USD AAPL 2024-01-01 100 means 1 AAPL == 100 USD at 2024-01-01.
    // the value are sorted in date order.
    records: HashMap<CommodityTag<'ctx>, HashMap<CommodityTag<'ctx>, Entry>>,
}

impl<'ctx> NaivePriceRepository<'ctx> {
    /// Copied from CachedPriceRepository, needs to be factored out properly.
    #[cfg(test)]
    fn convert(
        &self,
        ctx: &ReportContext<'ctx>,
        value: SingleAmount<'ctx>,
        commodity_with: CommodityTag<'ctx>,
        date: Date,
    ) -> Result<SingleAmount<'ctx>, SingleAmount<'ctx>> {
        if value.commodity == commodity_with {
            return Ok(value);
        }
        let rate = self
            .compute_price_table(ctx, commodity_with, date)
            .get(value.commodity)
            .map(|x| x.1);
        match rate {
            Some(rate) => Ok(SingleAmount::from_value(commodity_with, value.value * rate)),
            None => Err(value),
        }
    }

    fn compute_price_table(
        &self,
        ctx: &ReportContext<'ctx>,
        price_with: CommodityTag<'ctx>,
        date: Date,
    ) -> CommodityMap<WithDistance<Decimal>> {
        // minimize the distance, and then minimize the staleness.
        let mut queue: BinaryHeap<WithDistance<(CommodityTag<'ctx>, Decimal)>> = BinaryHeap::new();
        let mut distances: CommodityMap<WithDistance<Decimal>> =
            CommodityMap::with_capacity(ctx.commodities.len());
        queue.push(WithDistance(
            Distance {
                num_ledger_conversions: 0,
                num_all_conversions: 0,
                oldest: Reverse(date),
            },
            (price_with, Decimal::ONE),
        ));
        while let Some(curr) = queue.pop() {
            log::debug!("curr: {:?}", curr);
            let WithDistance(curr_dist, (prev, prev_rate)) = curr;
            if let Some(WithDistance(prev_dist, _)) = distances.get(prev)
                && *prev_dist < curr_dist
            {
                log::debug!(
                    "no need to update, prev_dist {:?} is smaller than curr_dist {:?}",
                    prev_dist,
                    curr_dist
                );
                continue;
            }
            for (j, Entry(source, rates)) in match self.records.get(&prev) {
                None => continue,
                Some(x) => x,
            } {
                let bound = rates.partition_point(|(record_date, _)| record_date <= &date);
                log::debug!(
                    "found next commodity #{} with date bound {}",
                    j.as_index(),
                    bound
                );
                if bound == 0 {
                    // we cannot find any rate information at the date (all rates are in future).
                    // let's treat rates are not available.
                    continue;
                }
                let (record_date, rate) = rates[bound - 1];
                let next_dist = curr_dist.extend(*source, record_date);
                let rate = prev_rate * rate;
                let next = WithDistance(next_dist.clone(), (*j, rate));
                let e: &mut Option<_> = distances.get_mut(*j);
                let updated = match e.as_mut() {
                    Some(e) => {
                        if *e <= next_dist {
                            false
                        } else {
                            *e = WithDistance(next_dist, rate);
                            true
                        }
                    }
                    None => {
                        *e = Some(WithDistance(next_dist, rate));
                        true
                    }
                };
                if !updated {
                    continue;
                }
                queue.push(next);
            }
        }
        distances
    }
}

/// Distance to minimize during the price DB computation.
///
/// Now this is using simple derived [Ord] logic,
/// but we can work on heuristic cost function instead.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Distance {
    /// Number of conversions with [`PriceSource::Ledger`] used to compute the rate.
    /// Minimize this because we assume [`PriceSource::PriceDB`] is more reliable
    /// than the one in Ledger.
    num_ledger_conversions: usize,
    /// Number of conversions used to compute the rate.
    num_all_conversions: usize,
    /// Staleness of the conversion rate: the date of the oldest rate used.
    ///
    /// The query date is fixed for a whole computation and every rate is
    /// recorded on or before it, so an older rate is a staler one.
    /// [`Reverse`] makes the older date the larger distance without
    /// computing any duration.
    oldest: Reverse<Date>,
}

impl Distance {
    fn extend(&self, source: PriceSource, record_date: Date) -> Self {
        let num_ledger_conversions = self.num_ledger_conversions
            + match source {
                PriceSource::Ledger => 1,
                PriceSource::PriceDB => 0,
            };
        Self {
            num_ledger_conversions,
            num_all_conversions: self.num_all_conversions + 1,
            oldest: std::cmp::max(self.oldest, Reverse(record_date)),
        }
    }
}

#[derive(Debug, Clone)]
struct WithDistance<T>(Distance, T);

impl<T> PartialEq for WithDistance<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T> PartialEq<Distance> for WithDistance<T> {
    fn eq(&self, other: &Distance) -> bool {
        self.0 == *other
    }
}

impl<T> Eq for WithDistance<T> {}

impl<T> PartialOrd for WithDistance<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl<T: Eq> PartialOrd<Distance> for WithDistance<T> {
    fn partial_cmp(&self, other: &Distance) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(other)
    }
}

impl<T: Eq> Ord for WithDistance<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use bumpalo::Bump;
    use jiff::civil::date;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;

    #[test]
    fn insert_price_rejects_invalid_price() {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let chf = ctx.commodities.ensure("CHF");
        let eur = ctx.commodities.ensure("EUR");
        let mut builder = PriceRepositoryBuilder::default();
        let mut insert = |x, y| {
            builder.insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 10, 1),
                    price_x: x,
                    price_y: y,
                },
            )
        };

        assert_eq!(
            Err(InvalidPriceError::NotPositive),
            insert(
                SingleAmount::from_value(chf, dec!(1)),
                SingleAmount::from_value(eur, dec!(0)),
            )
        );
        assert_eq!(
            Err(InvalidPriceError::NotPositive),
            insert(
                SingleAmount::from_value(chf, dec!(0)),
                SingleAmount::from_value(eur, dec!(1)),
            )
        );
        assert_eq!(
            Err(InvalidPriceError::NotPositive),
            insert(
                SingleAmount::from_value(chf, dec!(1)),
                SingleAmount::from_value(eur, dec!(-1)),
            )
        );
        assert_eq!(
            Err(InvalidPriceError::SameCommodity),
            insert(
                SingleAmount::from_value(chf, dec!(1)),
                SingleAmount::from_value(chf, dec!(2)),
            )
        );
        assert_eq!(
            Ok(()),
            insert(
                SingleAmount::from_value(chf, dec!(1)),
                SingleAmount::from_value(eur, dec!(1.1)),
            )
        );
        assert_eq!(builder.iter_events().count(), 2);
    }

    #[test]
    fn load_price_db_rejects_invalid_price() {
        for (content, want_line) in [
            ("P 2024-01-01 USD 150 JPY\nP 2024-01-02 USD 0 JPY\n", 2),
            ("P 2024-01-01 USD -150 JPY\n", 1),
            ("P 2024-01-01 USD 1 USD\n", 1),
        ] {
            let path = PathBuf::from("path/to/price.db");
            let fs = load::FakeFileSystem::from(HashMap::from([(
                path.clone(),
                content.as_bytes().to_vec(),
            )]));
            let arena = Bump::new();
            let mut ctx = ReportContext::new(&arena);
            let mut builder = PriceRepositoryBuilder::default();

            let got = builder
                .load_price_db(&mut ctx, &fs, &path)
                .expect_err("must fail");

            match got {
                LoadError::InvalidPrice(got_path, got_line, _) => {
                    assert_eq!((path, want_line), (got_path, got_line), "{content}")
                }
                _ => panic!("unexpected error {got:?} for {content}"),
            }
        }
    }

    #[test]
    fn price_db_computes_direct_price() {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let chf = ctx.commodities.ensure("CHF");
        let eur = ctx.commodities.ensure("EUR");
        let mut builder = PriceRepositoryBuilder::default();
        builder
            .insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 10, 1),
                    price_x: SingleAmount::from_value(eur, dec!(1)),
                    price_y: SingleAmount::from_value(chf, dec!(0.8)),
                },
            )
            .unwrap();

        let db = builder.build_naive();

        // before the event date, we can't convert the value, thus see Right.
        let got = db.convert(
            &ctx,
            SingleAmount::from_value(eur, dec!(1)),
            chf,
            date(2024, 9, 30),
        );
        assert_eq!(got, Err(SingleAmount::from_value(eur, dec!(1))));

        let got = db.convert(
            &ctx,
            SingleAmount::from_value(chf, dec!(10)),
            eur,
            date(2024, 9, 30),
        );
        assert_eq!(got, Err(SingleAmount::from_value(chf, dec!(10))));

        let got = db.convert(
            &ctx,
            SingleAmount::from_value(eur, dec!(1.0)),
            chf,
            date(2024, 10, 1),
        );
        assert_eq!(got, Ok(SingleAmount::from_value(chf, dec!(0.8))));

        let got = db.convert(
            &ctx,
            SingleAmount::from_value(chf, dec!(10.0)),
            eur,
            date(2024, 10, 1),
        );
        assert_eq!(got, Ok(SingleAmount::from_value(eur, dec!(12.5))));
    }

    #[test]
    fn price_db_computes_indirect_price() {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let chf = ctx.commodities.ensure("CHF");
        let eur = ctx.commodities.ensure("EUR");
        let usd = ctx.commodities.ensure("USD");
        let jpy = ctx.commodities.ensure("JPY");
        let mut builder = PriceRepositoryBuilder::default();

        builder
            .insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 10, 1),
                    price_x: SingleAmount::from_value(chf, dec!(0.8)),
                    price_y: SingleAmount::from_value(eur, dec!(1)),
                },
            )
            .unwrap();
        builder
            .insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 10, 2),
                    price_x: SingleAmount::from_value(eur, dec!(0.8)),
                    price_y: SingleAmount::from_value(usd, dec!(1)),
                },
            )
            .unwrap();
        builder
            .insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 10, 3),
                    price_x: SingleAmount::from_value(jpy, dec!(100)),
                    price_y: SingleAmount::from_value(usd, dec!(1)),
                },
            )
            .unwrap();

        // 1 EUR = 0.8 CHF
        // 1 USD = 0.8 EUR
        // 1 USD = 100 JPY
        // 1 CHF == 5/4 EUR == (5/4)*(5/4) USD == 156.25 JPY

        let db = builder.build_naive();

        let got = db.convert(
            &ctx,
            SingleAmount::from_value(chf, dec!(1)),
            jpy,
            date(2024, 10, 3),
        );
        assert_eq!(got, Ok(SingleAmount::from_value(jpy, dec!(156.25))));
    }

    #[rstest::rstest]
    #[case::fresh_via_usd(date(2024, 10, 1), date(2024, 10, 8), dec!(200))]
    #[case::fresh_via_eur(date(2024, 10, 8), date(2024, 10, 1), dec!(100))]
    fn price_db_prefers_fresher_path_of_same_length(
        #[case] eur_date: Date,
        #[case] usd_date: Date,
        #[case] want: Decimal,
    ) {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let chf = ctx.commodities.ensure("CHF");
        let eur = ctx.commodities.ensure("EUR");
        let usd = ctx.commodities.ensure("USD");
        let jpy = ctx.commodities.ensure("JPY");
        let mut builder = PriceRepositoryBuilder::default();
        let mut insert = |date, x, y| {
            builder
                .insert_price(
                    PriceSource::Ledger,
                    PriceEvent {
                        date,
                        price_x: x,
                        price_y: y,
                    },
                )
                .unwrap()
        };
        // CHF -> EUR -> JPY gives 100 JPY, and its oldest rate is on eur_date.
        insert(
            eur_date,
            SingleAmount::from_value(chf, dec!(1)),
            SingleAmount::from_value(eur, dec!(1)),
        );
        insert(
            date(2024, 10, 9),
            SingleAmount::from_value(eur, dec!(1)),
            SingleAmount::from_value(jpy, dec!(100)),
        );
        // CHF -> USD -> JPY gives 200 JPY, and its oldest rate is on usd_date.
        insert(
            usd_date,
            SingleAmount::from_value(chf, dec!(1)),
            SingleAmount::from_value(usd, dec!(1)),
        );
        insert(
            date(2024, 10, 9),
            SingleAmount::from_value(usd, dec!(1)),
            SingleAmount::from_value(jpy, dec!(200)),
        );

        let db = builder.build_naive();

        let got = db.convert(
            &ctx,
            SingleAmount::from_value(chf, dec!(1)),
            jpy,
            date(2024, 10, 10),
        );
        assert_eq!(got, Ok(SingleAmount::from_value(jpy, want)));
    }

    #[test]
    fn price_db_load_overrides_ledger_price() {
        let price_db =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/report/price_db.txt");
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let chf = ctx.commodities.ensure("CHF");
        let eur = ctx.commodities.ensure("EUR");
        let mut builder = PriceRepositoryBuilder::default();

        builder
            .insert_price(
                PriceSource::Ledger,
                PriceEvent {
                    date: date(2024, 1, 1),
                    price_x: SingleAmount::from_value(chf, dec!(0.8)),
                    price_y: SingleAmount::from_value(eur, dec!(1)),
                },
            )
            .unwrap();

        builder
            .load_price_db(&mut ctx, &load::ProdFileSystem, &price_db)
            .unwrap();

        let is_in_scope = |event: &PriceEvent<'_>| {
            event.date == date(2024, 1, 31)
                && ((event.price_x.commodity == chf && event.price_y.commodity == eur)
                    || (event.price_x.commodity == eur && event.price_y.commodity == chf))
        };
        let got: Vec<_> = builder.iter_events().collect();
        assert_eq!(got.len(), 21 * 2);
        assert!(
            got.iter()
                .all(|(source, _)| *source == PriceSource::PriceDB)
        );
        let mut filtered: Vec<_> = got
            .into_iter()
            .map(|(_, event)| event)
            .filter(is_in_scope)
            .collect();
        filtered.sort_by_key(|x| x.sort_key());
        let want = vec![
            PriceEvent {
                date: date(2024, 1, 31),
                price_x: SingleAmount::from_value(chf, Decimal::ONE),
                price_y: SingleAmount::from_value(eur, Decimal::ONE / dec!(0.9348)),
            },
            PriceEvent {
                date: date(2024, 1, 31),
                price_x: SingleAmount::from_value(eur, dec!(1)),
                price_y: SingleAmount::from_value(chf, dec!(0.9348)),
            },
        ];
        assert_eq!(want, filtered);
    }
}
