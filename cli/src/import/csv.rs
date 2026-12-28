mod field;
mod record;
mod utility;

use std::borrow::Cow;
use std::io::BufRead;
use std::io::BufReader;

use super::amount::OwnedAmount;
use super::config::{self, FieldKey};
use super::error::{AnnotateImportError, ImportError, ImportErrorKind, IntoImportError};
use super::extract;
use super::single_entry;
use utility::str_to_comma_decimal;

pub fn import<R: std::io::Read>(
    r: R,
    default_delimiter: &str,
    config: &config::Config,
) -> Result<Vec<single_entry::Txn>, ImportError> {
    let mut res: Vec<single_entry::Txn> = Vec::new();
    let mut br = BufReader::new(r);
    let mut rb = csv::ReaderBuilder::new();
    rb.flexible(true);
    let delimiter = if !config.format.delimiter.is_empty() {
        &config.format.delimiter
    } else {
        default_delimiter
    };
    if !delimiter.is_empty() {
        if delimiter.len() != 1 || !delimiter.is_ascii() {
            return Err(ImportError::new(
                ImportErrorKind::InvalidConfig,
                format!(
                    "delimiter must be a single ASCII char: got {}",
                    delimiter.escape_debug()
                ),
            ));
        }
        rb.delimiter(delimiter.as_bytes()[0]);
    }
    let skip_config = &config.format.skip.unwrap_or_default();
    let mut line_count: u64 = 0;
    for i in 0..skip_config.head {
        let mut skipped = String::new();
        br.read_line(&mut skipped)
            .into_import_err(ImportErrorKind::SourceFileReadFailed, || {
                format!("at skipped line {}", i + 1)
            })?;
        log::info!("skipped {}-th line: {}", i + 1, skipped.as_str().trim_end());
        line_count += 1;
    }
    let has_header = config.format.has_header.unwrap_or(true);
    rb.has_headers(has_header);
    let mut rdr = rb.from_reader(br);
    let header = if has_header {
        Some(rdr.headers().into_import_err(
            ImportErrorKind::SourceFileReadFailed,
            "failed to read CSV header",
        )?)
    } else {
        None
    };
    let resolver = field::FieldResolver::try_new(&config.format.fields, header)?;
    let extractor = extract::Extractor::from_config(record::CsvFormat, config)?;
    let default_conversion: &config::CommodityConversionSpec = &config.commodity.conversion;
    for record in rdr.records() {
        let record = record.into_import_err(
            ImportErrorKind::SourceFileReadFailed,
            "failed to read a CSV record",
        )?;
        let pos = record.position();
        if let Some(txn) =
            extract_transaction(config, &resolver, &extractor, default_conversion, &record)
                .annotate(|| {
                    let line = match pos {
                        Some(pos) => format!("{}", line_count + pos.line()),
                        None => "unknown line".to_string(),
                    };
                    format!("csv import failed at line {line}")
                })?
        {
            res.push(txn);
        }
    }
    match config.format.row_order.unwrap_or_default() {
        config::RowOrder::OldToNew => (),
        config::RowOrder::NewToOld => {
            res.reverse();
        }
    }
    Ok(res)
}

fn extract_transaction(
    config: &config::Config,
    resolver: &field::FieldResolver,
    extractor: &extract::Extractor,
    default_conversion: &config::CommodityConversionSpec,
    r: &csv::StringRecord,
) -> Result<Option<single_entry::Txn>, ImportError> {
    let pos = r.position().expect("csv record position");
    let datestr = resolver.extract(FieldKey::Date, r)?.into_import_err(
        ImportErrorKind::InvalidConfig,
        "input doesn't have date column",
    )?;
    if datestr.is_empty() {
        log::info!("skip empty date at line {}", pos.line());
        return Ok(None);
    }
    let date = jiff::civil::Date::strptime(config.format.date.as_str(), datestr.as_ref())
        .into_import_err(ImportErrorKind::InvalidSource, || {
            format!(
                "failed to parse {datestr} as date using format {}",
                config.format.date
            )
        })?;
    let original_payee = resolver.extract(FieldKey::Payee, r)?.into_import_err(
        ImportErrorKind::InvalidSource,
        "input doesn't have payee column",
    )?;
    let amount = resolver.amount(config.account_type, r)?;
    let balance = resolver
        .extract(FieldKey::Balance, r)?
        .map_or(Ok(None), |s| str_to_comma_decimal(&s))?;
    let secondary_amount = resolver
        .extract(FieldKey::SecondaryAmount, r)?
        .map_or(Ok(None), |s| str_to_comma_decimal(&s))?;
    let secondary_commodity = resolver.extract(FieldKey::SecondaryCommodity, r)?;
    let category = resolver.extract(FieldKey::Category, r)?;
    let commodity = resolver
        .extract(FieldKey::Commodity, r)?
        .unwrap_or_else(|| Cow::Borrowed(&config.commodity.primary));
    let rate = resolver
        .extract(FieldKey::Rate, r)?
        .map_or_else(|| Ok(None), |s| str_to_comma_decimal(&s))?;
    // this temporary record exists to handle the error on wrong template outside the extractor.
    let record = record::Record {
        payee: &original_payee,
        category: category.as_deref(),
        commodity: &commodity.clone(),
        secondary_commodity: secondary_commodity.as_deref(),
    };
    let fragment = extractor.extract(&record);
    let payee = fragment.payee.unwrap_or(&original_payee);
    let fragment = extract::Fragment {
        payee: Some(payee),
        ..fragment
    };
    let mut txn = fragment.new_txn(
        date,
        OwnedAmount {
            value: amount,
            commodity: commodity.clone().into_owned(),
        },
        || format!("line {}, payee={}", pos.line(), payee),
    );
    // Even though code is handled in the new_txn call above,
    // we need to set it again to have fallback onto the field.
    // It's not performance critical, so it's ok to apply twice.
    let code = fragment
        .code
        .map(String::from)
        .or(resolver.extract(FieldKey::Code, r)?.map(Cow::into_owned));
    txn.code_option(code);
    if let Some(note) = resolver.extract(FieldKey::Note, r)?
        && !note.trim().is_empty()
    {
        txn.add_comment(note.into_owned());
    }
    if let Some(b) = balance {
        txn.balance(OwnedAmount {
            value: b,
            commodity: commodity.clone().into_owned(),
        });
    }
    let default_conversion =
        if rate.is_some() && secondary_amount.is_some() && secondary_commodity.is_some() {
            Some(default_conversion)
        } else {
            None
        };
    let conversion = fragment
        .conversion
        .or(default_conversion)
        .filter(|x| !x.disabled.unwrap_or_default());
    if let Some(conv) = conversion {
        let rate = rate.into_import_err(
            ImportErrorKind::InvalidConfig,
            "no rate specified for transcation with conversion",
        )?;
        let secondary_commodity = conv
            .commodity
            .as_deref()
            .or(secondary_commodity.as_deref())
            .into_import_err(
                ImportErrorKind::InvalidConfig,
                concat!(
                    "either rewrite.conversion.commodity or",
                    " format.fields.secondary_commodity config must be set",
                    " for transaction with conversion"
                ),
            )?;
        let (target, rate, computed_transferred) = match conv.rate.unwrap_or_default() {
            config::ConversionRateMode::PriceOfPrimary => (
                commodity.clone().into_owned(),
                OwnedAmount {
                    commodity: secondary_commodity.to_owned(),
                    value: rate,
                },
                amount * rate,
            ),
            config::ConversionRateMode::PriceOfSecondary => (
                secondary_commodity.to_owned(),
                OwnedAmount {
                    commodity: commodity.clone().into_owned(),
                    value: rate,
                },
                amount / rate,
            ),
        };
        txn.rate(target, rate);
        let transferred = match conv.amount.unwrap_or_default() {
            config::ConversionAmountMode::Extract => secondary_amount.into_import_err(
                ImportErrorKind::InvalidConfig,
                "secondary_amount should be specified when conversion.amount is set to extract",
            )?,
            config::ConversionAmountMode::Compute => computed_transferred,
        };
        txn.transferred_amount(OwnedAmount {
            value: transferred,
            commodity: secondary_commodity.to_owned(),
        });
    }
    if let Some(charge) = resolver.extract(FieldKey::Charge, r)?
        && let Some(value) = str_to_comma_decimal(&charge)?
        && !value.is_zero()
    {
        if txn.has_transferred_amount() {
            txn.add_charge(OwnedAmount {
                value,
                commodity: commodity.into_owned(),
            });
        } else {
            // If transferred_amount isn't set,
            // Txn assumes dest_amount == -amount.
            // This conflicts with having charge, because
            // `dest_amount + charge` should be `-amount`.
            // This is achievable via `try_add_charge_not_included`.
            txn.try_add_charge_not_included(OwnedAmount {
                value,
                commodity: commodity.into_owned(),
            })?;
        }
    }
    Ok(Some(txn))
}

#[cfg(test)]
mod tests {
    use super::*;

    use indoc::indoc;
    use maplit::hashmap;
    use one_based::OneBasedU32;
    use rstest::rstest;

    use config::FieldPos;

    fn empty_config() -> config::Config {
        config::Config {
            path: "/not/used".to_string(),
            encoding: config::Encoding(encoding_rs::UTF_8),
            account: "Assets:Bank".to_string(),
            account_type: config::AccountType::Asset,
            operator: None,
            charge_account: None,
            commodity: config::AccountCommoditySpec::default(),
            format: config::FormatSpec::default(),
            output: config::OutputSpec::default(),
            rewrite: Vec::new(),
        }
    }

    #[test]
    fn import_fails_if_delimiter_is_non_ascii() {
        let input = "";
        let got_err = import(
            input.as_bytes(),
            "",
            &config::Config {
                format: config::FormatSpec {
                    delimiter: "闇".to_string(),
                    ..config::FormatSpec::default()
                },
                ..empty_config()
            },
        )
        .unwrap_err();

        assert_eq!(ImportErrorKind::InvalidConfig, got_err.error_kind());
        assert_eq!(
            "delimiter must be a single ASCII char: got 闇",
            got_err.message()
        );
    }

    #[test]
    fn import_fails_if_delimiter_is_multi_chars() {
        let input = "";
        let got_err = import(input.as_bytes(), "foobar", &empty_config()).unwrap_err();

        assert_eq!(ImportErrorKind::InvalidConfig, got_err.error_kind());
        assert_eq!(
            "delimiter must be a single ASCII char: got foobar",
            got_err.message()
        );
    }

    #[test]
    fn import_fails_if_columns_missing() {
        let input = indoc! {"
            date,payee,amount
            2025/01/02,foo
        "};
        let got_err = import(
            input.as_bytes(),
            "",
            &config::Config {
                format: config::FormatSpec {
                    file_type: None,
                    date: "%Y/%m/%d".to_string(),
                    fields: hashmap! {
                        FieldKey::Date => FieldPos::Index(OneBasedU32::from_one_based(1).unwrap()),
                        FieldKey::Payee => FieldPos::Index(OneBasedU32::from_one_based(2).unwrap()),
                        FieldKey::Amount => FieldPos::Index(OneBasedU32::from_one_based(3).unwrap()),
                    },
                    delimiter: "".to_string(),
                    skip: None,
                    has_header: None,
                    row_order: None,
                },
                ..empty_config()
            },
        )
        .unwrap_err();

        assert_eq!(ImportErrorKind::InvalidSource, got_err.error_kind());
        assert!(got_err.message().contains("csv record length too short"));
    }

    /// Config with date, payee, amount columns specified by index.
    fn indexed_config(has_header: Option<bool>, skip_head: i32) -> config::Config {
        config::Config {
            format: config::FormatSpec {
                date: "%Y/%m/%d".to_string(),
                fields: hashmap! {
                    FieldKey::Date => FieldPos::Index(OneBasedU32::from_one_based(1).unwrap()),
                    FieldKey::Payee => FieldPos::Index(OneBasedU32::from_one_based(2).unwrap()),
                    FieldKey::Amount => FieldPos::Index(OneBasedU32::from_one_based(3).unwrap()),
                },
                skip: Some(config::SkipSpec { head: skip_head }),
                has_header,
                ..config::FormatSpec::default()
            },
            ..empty_config()
        }
    }

    #[rstest]
    #[case::default(None, 0, 1)]
    #[case::with_header(Some(true), 0, 1)]
    #[case::without_header(Some(false), 0, 2)]
    #[case::without_header_skip_head(Some(false), 1, 1)]
    fn import_respects_has_header(
        #[case] has_header: Option<bool>,
        #[case] skip_head: i32,
        #[case] want_len: usize,
    ) {
        let input = indoc! {"
            2025/01/02,foo,10
            2025/01/03,bar,20
        "};

        let got = import(input.as_bytes(), "", &indexed_config(has_header, skip_head)).unwrap();

        assert_eq!(want_len, got.len());
    }

    #[test]
    fn import_succeeds_on_empty_input_without_header() {
        let got = import("".as_bytes(), "", &indexed_config(Some(false), 0)).unwrap();

        assert!(got.is_empty(), "want no transactions, got {got:?}");
    }

    #[test]
    fn import_error_has_line_number_without_header() {
        let input = indoc! {"
            skipped
            wrong date,foo,10
        "};

        let got_err = import(input.as_bytes(), "", &indexed_config(Some(false), 1)).unwrap_err();

        assert_eq!(ImportErrorKind::InvalidSource, got_err.error_kind());
        assert!(
            got_err.to_string().contains("csv import failed at line 2"),
            "unexpected error: {got_err}"
        );
    }
}
