//! Defines simplest [Decoration] [Ident], which does decorate nothing.
//! Also provides type aliases with [Ident].

use super::decoration::{Decorated, Decoration};

/// Ident is a [Decoration] that attaches no extra information.
/// Good to use if you just want a syntax type.
pub struct Ident;

impl Decoration for Ident {
    type Span = ();

    fn decorate_parser<PIn, I, O, E>(parser: PIn) -> impl winnow::Parser<I, Decorated<O, Self>, E>
    where
        I: winnow::stream::Stream + winnow::stream::Location,
        PIn: winnow::Parser<I, O, E>,
    {
        parser.map(Decorated::from)
    }
}

pub type LedgerEntry<'i> = super::LedgerEntry<'i, Ident>;
pub type LedgerStatement<'i> = super::LedgerStatement<'i, Ident>;
pub type AccountDeclaration<'i> = super::AccountDeclaration<'i, Ident>;
pub type AccountDetail<'i> = super::AccountDetail<'i, Ident>;
pub type CommodityDeclaration<'i> = super::CommodityDeclaration<'i, Ident>;
pub type CommodityDetail<'i> = super::CommodityDetail<'i, Ident>;
pub type Transaction<'i> = super::Transaction<'i, Ident>;
pub type Posting<'i> = super::Posting<'i, Ident>;
pub type PostingAmount<'i> = super::PostingAmount<'i, Ident>;
pub type Lot<'i> = super::Lot<'i, Ident>;
