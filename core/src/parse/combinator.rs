//! Defines abstracted utility to work with other parsers.

use winnow::{
    Parser,
    combinator::{opt, peek},
    error::ParserError,
};

/// Returns true if given parser would succeed, without consuming the input.
pub fn has_peek<I, O, E, F>(f: F) -> impl Parser<I, bool, E>
where
    F: Parser<I, O, E>,
    I: winnow::stream::Stream,
    E: ParserError<I>,
{
    peek(opt(f)).map(|x| x.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::testing::expect_parse_ok;

    use pretty_assertions::assert_eq;
    use winnow::token::take_while;

    #[test]
    fn has_peek_succeeds() {
        assert_eq!(
            expect_parse_ok(has_peek(take_while(1.., 'a'..='c')), "abcde"),
            ("abcde", true)
        );
        assert_eq!(
            expect_parse_ok(has_peek(take_while(1.., '0'..='3')), "abcde"),
            ("abcde", false)
        );
    }
}
