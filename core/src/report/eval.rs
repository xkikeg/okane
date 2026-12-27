//! Evaluation logics of expressions.
//!
//! # Value types
//!
//! Values with commodities form a hierarchy, from the narrowest to the widest:
//!
//! ```text
//! SingleAmount ⊂ PostingAmount ⊂ Amount
//!
//! Evaluated = Number | Single(SingleAmount) | Commodities(Amount)
//! ```
//!
//! * [`SingleAmount`] is exactly one commodity and its value, e.g. `10 USD`.
//!   The value may be zero, so this is the only type that can say
//!   "zero, in USD". Used for costs, lot prices and converted amounts.
//! * [`PostingAmount`] is either `Zero` or `Single(SingleAmount)`:
//!   what a single posting can carry. `10 USD` is `Single`,
//!   `0` or an elided zero is `Zero`, and `0 USD` stays `Single(0 USD)`.
//!   Balance assertion relies on the difference: `= 0 USD` checks only
//!   the USD part, while `= 0` requires the whole account to be zero.
//! * [`Amount`] holds any number of commodities. It never holds a zero value:
//!   a commodity summed up to zero is dropped, so zero is the empty map,
//!   and it cannot tell `0 USD` from `0`.
//!   Used where commodities mix: account balances, the transaction balance
//!   check and running totals.
//! * [`Evaluated`] is the result of evaluating an expression:
//!   * `Number`: a number without commodity, e.g. `2` in `(10 USD * 2)`.
//!   * `Single`: one commodity, kept even when zero.
//!   * `Commodities`: an [`Amount`] mixing commodities.
//!
//!   Arithmetic keeps the result as narrow as possible:
//!   `Single` +/- `Single` of the same commodity stays `Single`,
//!   so `(10 EUR - 10 EUR)` is `0 EUR`, and `Single` multiplied or divided
//!   by `Number` stays `Single`.
//!   Different commodities widen to `Commodities`.
//!   Adding or subtracting a `Number` and an amount is an error.
//!
//! # Conversions
//!
//! * Widening with [`From`] always succeeds:
//!   `SingleAmount` into `PostingAmount`, `Amount` or `Evaluated`,
//!   and `Amount` into `Evaluated`.
//!   Widening a zero `SingleAmount` into `Amount` drops it:
//!   that is the one place where the commodity of a zero is lost.
//! * Narrowing with [`TryFrom`] may fail:
//!   `Evaluated` into `SingleAmount`, `PostingAmount` or `Amount`
//!   (a `Number` converts into `Amount` only when it's zero),
//!   `Amount` into `PostingAmount` when it has more than one commodity,
//!   and `PostingAmount::Zero` into `SingleAmount`.
//!
//! A posting amount is evaluated into [`Evaluated`], converted into
//! [`PostingAmount`], keeping `0 USD` as is, and then added to [`Amount`] balances,
//! where zeros disappear.

mod amount;
mod error;
mod evaluated;
mod posting_amount;
mod single_amount;

pub use amount::Amount;
pub use error::{EvalError, OwnedEvalError};
pub use evaluated::Evaluated;
pub(super) use posting_amount::PostingAmount;
pub use single_amount::SingleAmount;

use std::marker::PhantomData;

use super::context::ReportContext;
use crate::syntax::expr::{self, ExprVisitor, Visitable};

/// Provides syntax tree evaluation, on top of [`EvalExpr`].
pub(crate) trait Evaluable<'i>: Visitable<'i> {
    /// Evaluate the self with mutable `ctx`, which allows unknown commodities in the expressions to be registered.
    fn eval_mut<'ctx>(
        &self,
        ctx: &mut ReportContext<'ctx>,
    ) -> Result<Evaluated<'ctx>, EvalError<'ctx>> {
        self.accept(&mut EvalExpr::new(RegisterCommodity(ctx)))
    }

    /// Evaluate the self with immutable `ctx`, which raises error on unknown commodities.
    fn eval<'ctx>(&self, ctx: &ReportContext<'ctx>) -> Result<Evaluated<'ctx>, EvalError<'ctx>> {
        self.accept(&mut EvalExpr::new(ResolveCommodity(ctx)))
    }
}

impl<'i, T: Visitable<'i> + ?Sized> Evaluable<'i> for T {}

/// [`ExprVisitor`] evaluating an expression into [`Evaluated`].
///
/// Handling of the leaf is delegated to `A`, which decides whether an unknown commodity gets
/// registered ([`Evaluable::eval_mut`]) or rejected ([`Evaluable::eval`]).
struct EvalExpr<'ctx, A>(A, PhantomData<ReportContext<'ctx>>);

impl<'ctx, A: EvalAmount<'ctx>> EvalExpr<'ctx, A> {
    fn new(eval_amount: A) -> Self {
        EvalExpr(eval_amount, PhantomData)
    }
}

impl<'i, 'ctx, A: EvalAmount<'ctx>> ExprVisitor<'i> for EvalExpr<'ctx, A> {
    type Output = Evaluated<'ctx>;
    type Error = EvalError<'ctx>;

    #[inline]
    fn visit_amount(&mut self, amount: &expr::Amount<'i>) -> Result<Self::Output, Self::Error> {
        self.0.eval_amount(amount)
    }

    fn visit_unary(&mut self, expr: &expr::UnaryOpExpr<'i>) -> Result<Self::Output, Self::Error> {
        match expr.op {
            expr::UnaryOp::Negate => {
                let val = self.visit_expr(&expr.expr)?;
                Ok(val.negate())
            }
        }
    }

    fn visit_binary(&mut self, expr: &expr::BinaryOpExpr<'i>) -> Result<Self::Output, Self::Error> {
        let lhs = self.visit_expr(&expr.lhs)?;
        let rhs = self.visit_expr(&expr.rhs)?;
        match expr.op {
            expr::BinaryOp::Add => lhs.check_add(rhs),
            expr::BinaryOp::Sub => lhs.check_sub(rhs),
            expr::BinaryOp::Mul => lhs.check_mul(rhs),
            expr::BinaryOp::Div => lhs.check_div(rhs),
        }
    }
}

/// Evaluation of the leaf amount, which is the only part [`EvalExpr`] varies on.
trait EvalAmount<'ctx> {
    fn eval_amount(&mut self, amount: &expr::Amount) -> Result<Evaluated<'ctx>, EvalError<'ctx>>;
}

/// [`EvalAmount`] registering the unknown commodities into the context.
struct RegisterCommodity<'a, 'ctx>(&'a mut ReportContext<'ctx>);

impl<'ctx> EvalAmount<'ctx> for RegisterCommodity<'_, 'ctx> {
    #[inline]
    fn eval_amount(&mut self, amount: &expr::Amount) -> Result<Evaluated<'ctx>, EvalError<'ctx>> {
        Ok(Evaluated::from_expr_amount_mut(self.0, amount))
    }
}

/// [`EvalAmount`] raising an error on the unknown commodities.
struct ResolveCommodity<'a, 'ctx>(&'a ReportContext<'ctx>);

impl<'ctx> EvalAmount<'ctx> for ResolveCommodity<'_, 'ctx> {
    #[inline]
    fn eval_amount(&mut self, amount: &expr::Amount) -> Result<Evaluated<'ctx>, EvalError<'ctx>> {
        Evaluated::from_expr_amount(self.0, amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use bumpalo::Bump;
    use maplit::btreemap;
    use pretty_assertions::assert_eq;
    use pretty_decimal::PrettyDecimal;
    use rstest::rstest;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    #[test]
    fn eval_expr_simple() {
        let input = expr::ValueExpr::Amount(expr::Amount {
            value: PrettyDecimal::plain(dec!(100.12345)),
            commodity: "USD".into(),
        });
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let got = input.eval_mut(&mut ctx).unwrap();
        let got: Amount<'_> = got.try_into().expect("not an amount");
        assert_eq!(
            btreemap! {
                ctx.commodities.ensure("USD") => dec!(100.12345),
            },
            got.into_values()
        );
    }

    #[test]
    fn eval_expr_add_negate() {
        let input = "(100 USD + 300 EUR + (-100 USD + 20,000 JPY))";
        let input: expr::ValueExpr<'static> = input.try_into().expect("must succeed to parse");
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let got = input.eval_mut(&mut ctx).unwrap();
        let got: Amount<'_> = got.try_into().expect("not an amount");
        assert_eq!(
            btreemap! {
                // 0 USD is dropped.
                ctx.commodities.ensure("EUR") => dec!(300),
                ctx.commodities.ensure("JPY") => dec!(20000),
            },
            got.into_values()
        );
    }

    #[rstest]
    #[case::literal("0 EUR")]
    #[case::sub("(10 EUR - 10 EUR)")]
    #[case::negate_add("(-(5 EUR) + 5 EUR)")]
    #[case::mul_zero("(3 EUR * 0)")]
    fn eval_expr_single_commodity_zero_keeps_commodity(#[case] input: &str) {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let eur = ctx.commodities.ensure("EUR");
        let expr: expr::ValueExpr = input.try_into().expect("must succeed to parse");
        let got: PostingAmount = expr.eval_mut(&mut ctx).and_then(|x| x.try_into()).unwrap();
        assert_eq!(
            PostingAmount::Single(SingleAmount::from_value(eur, dec!(0))),
            got
        );
    }

    #[rstest]
    #[case::number("0", None)]
    #[case::all_cancelled("(10 EUR + 5 USD - 10 EUR - 5 USD)", None)]
    #[case::one_left("(10 EUR + 5 USD - 10 EUR)", Some(dec!(5)))]
    fn eval_expr_mixed_commodities_zero_drops_commodity(
        #[case] input: &str,
        #[case] want_usd: Option<Decimal>,
    ) {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let usd = ctx.commodities.ensure("USD");
        let want = match want_usd {
            None => PostingAmount::Zero,
            Some(v) => PostingAmount::Single(SingleAmount::from_value(usd, v)),
        };
        let expr: expr::ValueExpr = input.try_into().expect("must succeed to parse");
        let got: PostingAmount = expr.eval_mut(&mut ctx).and_then(|x| x.try_into()).unwrap();
        assert_eq!(want, got);
    }

    #[test]
    fn eval_expr_complex() {
        let input = "((100 USD + 200 EUR) * 2 - 100 USD / 5)";
        let input: expr::ValueExpr = input.try_into().expect("must not fail to parse");
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let got = input.eval_mut(&mut ctx).unwrap();
        let got: Amount<'_> = got.try_into().expect("not an amount");
        assert_eq!(
            btreemap! {
                ctx.commodities.ensure("USD") => dec!(180),
                ctx.commodities.ensure("EUR") => dec!(400),
            },
            got.into_values()
        );
    }
}
