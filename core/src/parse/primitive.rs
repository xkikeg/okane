//! Defines parser functions for the primitive types used in Ledger format.

use chrono::NaiveDate;
use pretty_decimal::{self, PrettyDecimal};
use winnow::{
    Parser,
    ascii::digit1,
    combinator::trace,
    error::{FromExternalError, ParserError},
    stream::{AsChar, Stream, StreamIsPartial},
    token::{one_of, take_till, take_while},
};

/// Parses comma separated decimal.
pub fn pretty_decimal<'a, I, E>(input: &mut I) -> winnow::Result<PrettyDecimal, E>
where
    I: Stream<Slice = &'a str> + StreamIsPartial,
    E: ParserError<I> + FromExternalError<I, pretty_decimal::ParseError>,
    <I as Stream>::Token: AsChar,
{
    trace(
        "primitive::comma_decimal",
        take_while(1.., |c: <I as Stream>::Token| {
            let c = c.as_char();
            c.is_ascii_digit() || c == '-' || c == ',' || c == '.'
        })
        .try_map(str::parse),
    )
    .parse_next(input)
}

const NON_COMMODITY_CHARS: &[u8] = b" \t\r\n0123456789.,;:?!-+*/^&|=<>[](){}@";

/// Parses commodity in greedy manner.
/// Returns empty string if the upcoming characters are not valid as commodity to support empty commodity.
pub fn commodity<I, E>(input: &mut I) -> winnow::Result<<I as Stream>::Slice, E>
where
    I: Stream + StreamIsPartial,
    E: ParserError<I>,
    <I as Stream>::Token: AsChar,
{
    // Quoted commodity not supported.
    trace("primitive::commodity", take_till(0.., NON_COMMODITY_CHARS)).parse_next(input)
}

/// Error for numbers that don't make a date, such as `2024/02/30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{year:04}/{month:02}/{day:02} is not a valid date")]
pub struct InvalidDate {
    year: i32,
    month: u32,
    day: u32,
}

/// Parses date in `yyyy/mm/dd` or `yyyy-mm-dd` format.
///
/// Month and day may be unpadded, but both separators must be the same.
pub fn date<'a, I, E>(input: &mut I) -> winnow::Result<NaiveDate, E>
where
    I: Stream<Slice = &'a str> + StreamIsPartial,
    E: ParserError<I> + FromExternalError<I, InvalidDate>,
    <I as Stream>::Token: AsChar + Clone,
{
    trace("primitive::date", move |input: &mut I| {
        let year = digit1.parse_to().parse_next(input)?;
        let sep = one_of(['/', '-']).parse_next(input)?;
        let month = digit1.parse_to().parse_next(input)?;
        one_of(sep.as_char()).parse_next(input)?;
        let day = digit1.parse_to().parse_next(input)?;
        Ok((year, month, day))
    })
    .try_map(|(year, month, day)| {
        NaiveDate::from_ymd_opt(year, month, day).ok_or(InvalidDate { year, month, day })
    })
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::testing::expect_parse_ok;

    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;
    use winnow::error::{ContextError, ErrMode, InputError};

    #[test]
    fn comma_decimal_parses_valid_inputs() {
        assert_eq!(
            expect_parse_ok(pretty_decimal, "123"),
            ("", PrettyDecimal::unformatted(dec!(123)))
        );
        assert_eq!(
            expect_parse_ok(pretty_decimal, "-12,345.67 JPY"),
            (" JPY", PrettyDecimal::comma3dot(dec!(-12345.67)))
        );
        assert_eq!(
            expect_parse_ok(pretty_decimal, "-012.3$"),
            ("$", PrettyDecimal::unformatted(dec!(-12.3)))
        );
    }

    #[test]
    fn comma_decimal_fails_on_invalid_inputs() {
        assert_eq!(
            pretty_decimal.parse_peek("不可能"),
            Err(ErrMode::Backtrack(InputError::at("不可能")))
        );
        assert_eq!(
            pretty_decimal.parse_peek("!"),
            Err(ErrMode::Backtrack(InputError::at("!")))
        );
    }

    #[test]
    fn commodity_parses_valid_inputs() {
        assert_eq!(expect_parse_ok(commodity, "USD "), (" ", "USD"));
        assert_eq!(expect_parse_ok(commodity, "JPY\n"), ("\n", "JPY"));
        assert_eq!(expect_parse_ok(commodity, "$ $"), (" $", "$"));
        assert_eq!(expect_parse_ok(commodity, "£ "), (" ", "£"));
    }

    #[test]
    fn commodity_returns_empty_invalid() {
        assert_eq!(expect_parse_ok(commodity, "123"), ("123", ""));
        assert_eq!(expect_parse_ok(commodity, " "), (" ", ""));
    }

    #[test]
    fn date_parses_valid_inputs() {
        let res = expect_parse_ok(date, "2022/01/15");
        assert_eq!(res, ("", NaiveDate::from_ymd_opt(2022, 1, 15).unwrap()));

        let res = expect_parse_ok(date, "2022/2/3");
        assert_eq!(res, ("", NaiveDate::from_ymd_opt(2022, 2, 3).unwrap()));

        let res = expect_parse_ok(date, "2022-01-15");
        assert_eq!(res, ("", NaiveDate::from_ymd_opt(2022, 1, 15).unwrap()));
    }

    #[test]
    fn date_fails_on_invalid_inputs() {
        assert_eq!(
            date.parse_peek("not a date"),
            Err(ErrMode::Backtrack(InputError::at("not a date")))
        );
        assert_eq!(
            date.parse_peek("2022/01"),
            Err(ErrMode::Backtrack(InputError::at("")))
        );
        assert_eq!(
            date.parse_peek("2022/01-15"),
            Err(ErrMode::Backtrack(InputError::at("-15")))
        );
        assert_eq!(
            date.parse_peek("2022/13/21"),
            Err(ErrMode::Backtrack(InputError::at("2022/13/21")))
        );
    }

    #[test]
    fn date_reports_nonexistent_date() {
        let err = date::<&str, ContextError>
            .parse_peek("2024/2/30")
            .unwrap_err();
        let cause = err.cause().unwrap().to_string();
        assert_eq!(cause, "2024/02/30 is not a valid date");
    }
}
