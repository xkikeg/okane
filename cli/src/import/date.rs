//! Parses dates of import sources.

use jiff::{civil::Date, fmt::strtime::BrokenDownTime};

/// Parses `input` as a date in `format`, as [`Date::strptime`] does, except
/// that a two-digit year (`%y`) is always in 2000-2099.
///
/// jiff reads `%y` as 1969-2068, as POSIX does. Bank statements and CSV
/// exports are from this century, so `69` must be 2069, not 1969.
pub(crate) fn parse_date(format: &str, input: &str) -> Result<Date, jiff::Error> {
    let mut tm = BrokenDownTime::parse(format, input)?;
    if has_two_digit_year(format)
        && let Some(year) = tm.year()
        && year < 2000
    {
        tm.set_year(Some(year + 100))?;
    }
    tm.to_date()
}

/// Whether `format` has the `%y` conversion, with or without flags and width
/// such as `%-y` or `%_2y`.
fn has_two_digit_year(format: &str) -> bool {
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            continue;
        }
        // Skip the flags, width and other modifiers up to the conversion.
        let conversion =
            chars.find(|c| !matches!(c, '-' | '_' | '0'..='9' | '^' | '#' | ':' | '.'));
        if conversion == Some('y') {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    use jiff::civil::date;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("%d.%m.%y", "01.02.00", date(2000, 2, 1))]
    #[case("%d.%m.%y", "01.02.68", date(2068, 2, 1))]
    #[case("%d.%m.%y", "01.02.69", date(2069, 2, 1))]
    #[case("%d.%m.%y", "31.12.99", date(2099, 12, 31))]
    #[case("%-d/%-m/%_y", "1/2/99", date(2099, 2, 1))]
    #[case("%Y-%m-%d", "1969-02-01", date(1969, 2, 1))]
    #[case("%m/%d/%Y", "1/5/2024", date(2024, 1, 5))]
    // `%%y` is a literal `%y`, not a two-digit year.
    #[case("%Y-%m-%d %%y", "1999-01-02 %y", date(1999, 1, 2))]
    fn parse_date_reads_two_digit_year_in_this_century(
        #[case] format: &str,
        #[case] input: &str,
        #[case] want: Date,
    ) {
        assert_eq!(parse_date(format, input).unwrap(), want);
    }

    #[test]
    fn parse_date_fails_on_invalid_date() {
        parse_date("%d.%m.%y", "30.02.24").unwrap_err();
        parse_date("%Y-%m-%d", "2024-1").unwrap_err();
    }
}
