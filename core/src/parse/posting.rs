//! Parser about ledger postings.

use std::borrow::Cow;

use winnow::{
    ModalResult, Parser,
    ascii::space0,
    combinator::{
        alt, cond, cut_err, delimited, eof, fail, opt, peek, preceded, repeat_till, terminated,
        trace,
    },
    error::{FromExternalError, ParserError, StrContext},
    stream::{AsChar, Stream, StreamIsPartial},
    token::{literal, one_of, take_till},
};

use crate::{
    parse::{
        character::{line_ending_or_eof_or_semi, paren},
        combinator::has_peek,
        expr, metadata, primitive,
    },
    syntax::{
        self,
        decoration::{Decorated, Decoration},
    },
};

/// Parses one line of posting, including the last newline.
/// Note this can actually consume multiple lines,
/// if there are metadata lines below.
pub fn posting<'i, Deco, Input>(input: &mut Input) -> ModalResult<syntax::Posting<'i, Deco>>
where
    Deco: Decoration,
    Input: Stream<Token = char, Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Location
        + winnow::stream::Compare<&'static str>
        + winnow::stream::FindSlice<(char, char)>
        + Clone,
    <Input as Stream>::Token: AsChar + Clone,
{
    trace("posting::posting", move |input: &mut Input| {
        let clear_state = preceded(space0, metadata::clear_state).parse_next(input)?;
        let account = posting_account::<Deco, _, _>
            .context(StrContext::Label("account of the posting"))
            .parse_next(input)?;
        let shortcut_amount = has_peek(line_ending_or_eof_or_semi).parse_next(input)?;
        if shortcut_amount {
            let metadata = metadata::block_metadata.parse_next(input)?;
            return Ok(syntax::Posting {
                clear_state,
                metadata,
                ..syntax::Posting::new(account)
            });
        }
        // The amount can be omitted only when the balance follows.
        // Don't use opt() here, as it discards the error in the amount.
        let has_amount = !has_peek(one_of('=')).parse_next(input)?;
        let amount = cond(has_amount, terminated(posting_amount, space0))
            .context(StrContext::Label("amount of the posting"))
            .parse_next(input)?;
        let balance = opt(Deco::decorate_parser(delimited(
            (one_of('='), space0),
            cut_err(expr::value_expr),
            space0,
        )))
        .context(StrContext::Label("balance of the posting"))
        .parse_next(input)?;
        let metadata = metadata::block_metadata
            .context(StrContext::Label("metadata section of the posting"))
            .parse_next(input)?;
        Ok(syntax::Posting {
            clear_state,
            amount,
            balance,
            metadata,
            ..syntax::Posting::new(account)
        })
    })
    .context(StrContext::Label("posting of the transaction"))
    .parse_next(input)
}

/// Parses the posting account name.
fn posting_account<'i, Deco, Input, E>(
    input: &mut Input,
) -> winnow::Result<Decorated<Cow<'i, str>, Deco>, E>
where
    Deco: Decoration,
    Input: Stream<Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Location
        + winnow::stream::Compare<&'static str>,
    <Input as Stream>::Token: AsChar + Clone,
    E: ParserError<Input>,
{
    trace(
        "posting::posting_account",
        terminated(
            Deco::decorate_parser(
                repeat_till(
                    1..,
                    // at most one space, followed by account capable chars.
                    (opt(" "), take_till(1.., b"\n\r; \t")),
                    // stop when you can see double space, or terminate char.
                    // you need opt(" ") for the case like ` \t`.
                    peek(alt((
                        "  ",
                        (opt(" "), one_of(('\t', ';', '\r', '\n'))).take(),
                        (opt(" "), eof).take(),
                    ))),
                )
                // let repeat_till accumulated into () (unit)
                .map(|((), _)| ())
                .take()
                .map(|x: &str| Cow::Borrowed(x.trim_start())),
            ),
            space0,
        ),
    )
    .parse_next(input)
}

fn posting_amount<'i, Deco, Input>(
    input: &mut Input,
) -> ModalResult<syntax::PostingAmount<'i, Deco>>
where
    Deco: Decoration,
    Input: Stream<Token = char, Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Location
        + winnow::stream::Compare<&'static str>
        + std::clone::Clone,
    <Input as Stream>::Token: AsChar + Clone,
{
    let amount = terminated(Deco::decorate_parser(expr::value_expr), space0).parse_next(input)?;
    let lot = lot(input)?;
    let cost = opt(Deco::decorate_parser(posting_cost)).parse_next(input)?;
    Ok(syntax::PostingAmount { amount, cost, lot })
}

fn lot<'i, Deco, Input>(input: &mut Input) -> ModalResult<syntax::Lot<'i, Deco>>
where
    Deco: Decoration,
    Input: Stream<Token = char, Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Location
        + winnow::stream::Compare<&'static str>
        + Clone,
    <Input as Stream>::Token: AsChar + Clone,
{
    space0.void().parse_next(input)?;
    let mut lot = syntax::Lot::default();
    loop {
        let open = peek(opt(one_of(['(', '[', '{']))).parse_next(input)?;
        match open {
            None => return Ok(lot),
            Some('{') if lot.price.is_none() => {
                let amount = Deco::decorate_parser(lot_amount)
                    .context(StrContext::Label(
                        "lot price: expression is not supported yet, only bare amount is allowed",
                    ))
                    .parse_next(input)?;
                lot.price = Some(amount);
            }
            Some('{') => {
                return fail
                    .context(StrContext::Label("lot price duplicated"))
                    .parse_next(input);
            }
            Some('[') if lot.date.is_none() => {
                let date = delimited(
                    (one_of('['), space0),
                    primitive::date,
                    (space0, one_of(']')),
                )
                .context(StrContext::Label("lot date"))
                .parse_next(input)?;
                lot.date = Some(date);
            }
            Some('[') => {
                return fail
                    .context(StrContext::Label("lot date duplicated"))
                    .parse_next(input);
            }
            Some('(') if lot.note.is_none() => {
                let note = paren(take_till(1.., ['(', ')', '@']))
                    .context(StrContext::Label("lot note"))
                    .parse_next(input)?;
                lot.note = Some(note.into());
            }
            Some('(') => {
                return fail
                    .context(StrContext::Label("lot note duplicated"))
                    .parse_next(input);
            }
            Some(c) => unreachable!("unexpected lot opening {}", c),
        }
        space0.parse_next(input)?;
    }
}

/// Parses the lot price, which must be a bare amount as in Ledger.
fn lot_amount<'i, Input, E>(input: &mut Input) -> winnow::Result<syntax::Exchange<'i>, E>
where
    Input: Stream<Token = char, Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Compare<&'static str>
        + Clone,
    <Input as Stream>::Token: AsChar + Clone,
    E: ParserError<Input> + FromExternalError<Input, pretty_decimal::ParseError>,
{
    let is_total = has_peek(literal("{{")).parse_next(input)?;
    if is_total {
        delimited(
            (literal("{{"), space0),
            expr::amount.map(syntax::expr::ValueExpr::Amount),
            (space0, literal("}}")),
        )
        .parse_next(input)
        .map(syntax::Exchange::Total)
    } else {
        delimited(
            (literal("{"), space0),
            expr::amount.map(syntax::expr::ValueExpr::Amount),
            (space0, literal("}")),
        )
        .parse_next(input)
        .map(syntax::Exchange::Rate)
    }
}

/// Parses the cost, either total (`@@`) or rate (`@`).
fn posting_cost<'i, Input>(input: &mut Input) -> ModalResult<syntax::Exchange<'i>>
where
    Input: Stream<Token = char, Slice = &'i str>
        + StreamIsPartial
        + winnow::stream::Compare<&'static str>
        + Clone,
    <Input as Stream>::Token: AsChar + Clone,
{
    trace(
        "posting::posting_cost",
        alt((
            preceded((literal("@@"), space0), cut_err(expr::value_expr))
                .map(syntax::Exchange::Total),
            preceded((literal("@"), space0), cut_err(expr::value_expr)).map(syntax::Exchange::Rate),
        ))
        .context(StrContext::Label("cost of the posting")),
    )
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    use assert_matches::assert_matches;
    use indoc::indoc;
    use jiff::civil::date;
    use pretty_assertions::assert_eq;
    use pretty_decimal::PrettyDecimal;
    use rstest::rstest;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;
    use syntax::plain;
    use winnow::LocatingSlice;

    use crate::{
        parse::testing::expect_parse_ok,
        syntax::plain::{Lot, Posting, PostingAmount},
    };

    #[test]
    fn posting_cost_parses_valid_input() {
        assert_eq!(
            expect_parse_ok(posting_amount, "100 EUR @ 1.2 CHF"),
            (
                "",
                syntax::plain::PostingAmount {
                    amount: syntax::expr::ValueExpr::Amount(syntax::expr::Amount {
                        value: PrettyDecimal::unformatted(dec!(100)),
                        commodity: "EUR".into()
                    })
                    .into(),
                    cost: Some(
                        syntax::Exchange::Rate(syntax::expr::ValueExpr::Amount(
                            syntax::expr::Amount {
                                value: PrettyDecimal::unformatted(dec!(1.2)),
                                commodity: "CHF".into(),
                            }
                        ))
                        .into()
                    ),
                    lot: syntax::Lot::default(),
                }
            )
        );
        assert_eq!(
            expect_parse_ok(posting_amount, "1000 EUR @@ 1,020 CHF"),
            (
                "",
                PostingAmount {
                    amount: syntax::expr::ValueExpr::Amount(syntax::expr::Amount {
                        value: PrettyDecimal::plain(dec!(1000)),
                        commodity: "EUR".into()
                    })
                    .into(),
                    cost: Some(
                        syntax::Exchange::Total(syntax::expr::ValueExpr::Amount(
                            syntax::expr::Amount {
                                value: PrettyDecimal::comma3dot(dec!(1020)),
                                commodity: "CHF".into(),
                            }
                        ))
                        .into()
                    ),
                    lot: syntax::Lot::default()
                }
            )
        );
    }

    #[test]
    fn posting_many_comments() {
        let input: &str = " Expenses:Commissions    1 USD ; Payee: My Card\n ;Date ::  [2022-3-4] \n ; My card took commission\n ; :financial:経済:\n";
        assert_eq!(
            expect_parse_ok(posting, input),
            (
                "",
                Posting {
                    amount: Some(
                        syntax::expr::ValueExpr::Amount(syntax::expr::Amount {
                            value: PrettyDecimal::unformatted(dec!(1)),
                            commodity: "USD".into(),
                        })
                        .into()
                    ),
                    metadata: vec![
                        syntax::Metadata::KeyValueTag {
                            key: "Payee".into(),
                            value: syntax::MetadataValue::Text("My Card".into()),
                        },
                        syntax::Metadata::KeyValueTag {
                            key: "Date".into(),
                            value: syntax::MetadataValue::Expr("[2022-3-4]".into()),
                        },
                        syntax::Metadata::Comment("My card took commission".into()),
                        syntax::Metadata::WordTags(vec!["financial".into(), "経済".into(),],),
                    ],
                    ..Posting::new_untracked("Expenses:Commissions")
                }
            )
        )
    }

    #[test]
    fn posting_clear_state_pending() {
        let input = " !Expenses\n";
        assert_eq!(
            expect_parse_ok(posting, input),
            (
                "",
                Posting {
                    clear_state: syntax::ClearState::Pending,
                    ..Posting::new_untracked("Expenses")
                }
            )
        );
    }

    #[test]
    fn posting_clear_state_cleared() {
        let input = " *  Expenses   100 JPY\n";
        assert_eq!(
            expect_parse_ok(posting, input),
            (
                "",
                Posting {
                    clear_state: syntax::ClearState::Cleared,
                    amount: Some(PostingAmount {
                        amount: syntax::expr::ValueExpr::Amount(syntax::expr::Amount {
                            value: PrettyDecimal::unformatted(dec!(100)),
                            commodity: "JPY".into()
                        })
                        .into(),
                        cost: None,
                        lot: Lot::default()
                    }),
                    ..Posting::new_untracked("Expenses")
                }
            )
        );
    }

    fn posting_account<'a, E>(input: &mut LocatingSlice<&'a str>) -> winnow::Result<Cow<'a, str>, E>
    where
        E: ParserError<LocatingSlice<&'a str>>,
    {
        super::posting_account::<plain::Ident, _, E>(input).map(Decorated::into_undecorated)
    }

    #[test]
    fn posting_account_returns_minimal() {
        let input = indoc! {"
            Account Value     ;
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            (";\nnext_token\n", Cow::Borrowed("Account Value"))
        );
        let input = indoc! {"
            Account Value\t\t
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            ("\nnext_token\n", Cow::Borrowed("Account Value"))
        );
        let input = indoc! {"
            Account Value
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            ("\nnext_token\n", Cow::Borrowed("Account Value"))
        );
    }

    #[test]
    fn posting_account_unicode() {
        // ends with double spaces
        let input = indoc! {"
            資産:銀行     ;
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            (";\nnext_token\n", Cow::Borrowed("資産:銀行"))
        );

        // ends with tab
        let input = indoc! {"
            負債:クレカ\t
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            ("\nnext_token\n", Cow::Borrowed("負債:クレカ"))
        );

        // end with the newline
        let input = indoc! {"
            ピカチュウ
            next_token
        "};
        assert_eq!(
            expect_parse_ok(posting_account, input),
            ("\nnext_token\n", Cow::Borrowed("ピカチュウ"))
        );

        // end with the semi-colon
        let input = "ピカチュウ ;next_token";
        assert_eq!(
            expect_parse_ok(posting_account, input),
            (";next_token", Cow::Borrowed("ピカチュウ"))
        );
    }

    #[rstest]
    #[case::positive("{1.2 USD}", dec!(1.2), "USD")]
    #[case::negative_with_spaces("{ -1.2 USD }", dec!(-1.2), "USD")]
    #[case::without_commodity("{10}", dec!(10), "")]
    fn lot_price_takes_bare_amount(
        #[case] input: &str,
        #[case] value: Decimal,
        #[case] commodity: &str,
    ) {
        let amount = || {
            syntax::expr::ValueExpr::Amount(syntax::expr::Amount {
                value: PrettyDecimal::unformatted(value),
                commodity: commodity.into(),
            })
        };
        assert_eq!(
            expect_parse_ok(lot_amount, input),
            ("", syntax::Exchange::Rate(amount()))
        );
        assert_eq!(
            expect_parse_ok(lot_amount, &format!("{{{input}}}")),
            ("", syntax::Exchange::Total(amount()))
        );
    }

    /// Parses the invalid posting, and returns the error message and the rest of the input
    /// where the error is reported.
    fn expect_posting_err(input: &str) -> (String, &str) {
        let mut stream = LocatingSlice::new(input);
        let err = posting::<plain::Ident, _>
            .parse_next(&mut stream)
            .expect_err("should fail")
            .into_inner()
            .unwrap();
        (err.to_string(), *stream)
    }

    #[rstest]
    #[case::paren("{(1000.00/10 USD)}")]
    #[case::paren_with_spaces("{ (100 USD) }")]
    #[case::total("{{(1000 USD + 1 USD)}}")]
    #[case::without_paren("{1000.00/10 USD}")]
    #[case::negated_paren("{-(100 USD)}")]
    fn posting_rejects_expression_as_lot_price(#[case] price: &str) {
        let input = format!(" Assets:Brokers    -10 FOOBAR {price} @ 110 USD\n");
        let (message, _) = expect_posting_err(&input);
        assert!(
            message.starts_with("invalid lot price: expression is not supported yet"),
            "{message}"
        );
    }

    #[rstest]
    #[case::amount("foo", "invalid amount of the posting", "foo\n")]
    #[case::amount_expr("(10 USD + )", "invalid amount of the posting", "+ )\n")]
    #[case::lot_price_duplicated(
        "1 A {1 USD} {2 USD}",
        "invalid lot price duplicated",
        "{2 USD}\n"
    )]
    #[case::lot_date(
        "1 A [2024/13/01]",
        "invalid lot date\n2024/13/01 is not a valid date",
        "2024/13/01]\n"
    )]
    #[case::lot_date_duplicated(
        "1 A [2024/01/01] [2024/01/02]",
        "invalid lot date duplicated",
        "[2024/01/02]\n"
    )]
    #[case::lot_note("1 A (foo", "invalid lot note", "")]
    #[case::rate_cost("1 A @ foo", "invalid cost of the posting", "foo\n")]
    #[case::total_cost("1 A @@ foo", "invalid cost of the posting", "foo\n")]
    #[case::balance("1 A = foo", "invalid balance of the posting", "foo\n")]
    #[case::balance_only("= foo", "invalid balance of the posting", "foo\n")]
    #[case::trailing("1 A foo", "invalid metadata section of the posting", "foo\n")]
    fn posting_error_points_at_the_wrong_part(
        #[case] rest: &str,
        #[case] want_message: &str,
        #[case] want_remaining: &str,
    ) {
        let input = format!(" Assets:Brokers    {rest}\n");
        let (message, remaining) = expect_posting_err(&input);
        assert_eq!(
            (want_message, want_remaining),
            (message.as_str(), remaining)
        );
    }

    #[test]
    fn posting_accepts_expression_except_lot_price() {
        let input = " Assets    (2 * 5 OKANE) {100 USD} @ (220 / 2 USD) = (5 + 5 OKANE)\n";
        let (remaining, got): (_, Posting) = expect_parse_ok(posting, input);
        assert_eq!(remaining, "");
        let amount = got.amount.unwrap();
        assert_matches!(
            amount.amount.as_undecorated(),
            syntax::expr::ValueExpr::Paren(_)
        );
        assert_matches!(
            amount.cost.unwrap().as_undecorated(),
            syntax::Exchange::Rate(syntax::expr::ValueExpr::Paren(_))
        );
        assert_matches!(
            got.balance.unwrap().as_undecorated(),
            syntax::expr::ValueExpr::Paren(_)
        );
    }

    #[test]
    fn lot_random_input() {
        let segment = [" {  200 JPY }", " [ 2022/09/01 ]", "  (note foobar)"];
        for i in 0..=2 {
            for j in 0..=2 {
                for k in 0..=2 {
                    let want_fail = i == j || j == k || i == k;
                    let input = format!("{}{}{}", segment[i], segment[j], segment[k]);
                    if want_fail {
                        preceded(space0, lot::<plain::Ident, _>)
                            .parse_peek(LocatingSlice::new(input.as_str()))
                            .expect_err("should fail");
                    } else {
                        assert_eq!(
                            expect_parse_ok(preceded(space0, lot), input.as_str()),
                            (
                                "",
                                syntax::plain::Lot {
                                    price: Some(
                                        syntax::Exchange::Rate(syntax::expr::ValueExpr::Amount(
                                            syntax::expr::Amount {
                                                value: PrettyDecimal::unformatted(dec!(200)),
                                                commodity: "JPY".into()
                                            }
                                        ))
                                        .into()
                                    ),
                                    date: Some(date(2022, 9, 1)),
                                    note: Some("note foobar".into()),
                                }
                            )
                        )
                    }
                }
            }
        }
    }
}
