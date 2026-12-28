//! Provides [Tracking] decoration, which attaches [Tracked] span information
//! into syntax types so that report can raise error with the right position.

use std::ops::Range;

use super::decoration::{Decorated, Decoration};

/// Tracking provides [Tracked] decoration for syntax types.
pub struct Tracking;

impl Decoration for Tracking {
    type Span = TrackedSpan;

    fn decorate_parser<PIn, I, O, E>(parser: PIn) -> impl winnow::Parser<I, Decorated<O, Self>, E>
    where
        I: winnow::stream::Stream + winnow::stream::Location,
        PIn: winnow::Parser<I, O, E>,
    {
        use winnow::Parser;
        parser
            .with_span()
            .map(|(value, span)| Tracked::new(value, TrackedSpan(span)))
    }
}

pub type LedgerEntry<'i> = super::LedgerEntry<'i, Tracking>;
pub type LedgerStatement<'i> = super::LedgerStatement<'i, Tracking>;
pub type AccountDeclaration<'i> = super::AccountDeclaration<'i, Tracking>;
pub type AccountDetail<'i> = super::AccountDetail<'i, Tracking>;
pub type CommodityDeclaration<'i> = super::CommodityDeclaration<'i, Tracking>;
pub type CommodityDetail<'i> = super::CommodityDetail<'i, Tracking>;
pub type Transaction<'i> = super::Transaction<'i, Tracking>;
pub type Posting<'i> = super::Posting<'i, Tracking>;
pub type PostingAmount<'i> = super::PostingAmount<'i, Tracking>;
pub type Lot<'i> = super::Lot<'i, Tracking>;

/// Span of the tracked item within the original `&str`.
/// Later one can convert this span into the range within the parsed str with
/// [`ParsedSpan::resolve()`][crate::parse::ParsedSpan::resolve()].
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct TrackedSpan(Range<usize>);

impl TrackedSpan {
    /// Returns the implementation of the span.
    /// Note this is relative to the original string,
    /// not the local index in the string.
    pub(crate) fn as_range(&self) -> Range<usize> {
        self.0.clone()
    }

    /// Creates an instance, only for unit test.
    #[cfg(test)]
    pub fn new(span: Range<usize>) -> TrackedSpan {
        TrackedSpan(span)
    }
}

/// Tracked provides the struct with position tracking.
pub type Tracked<T> = Decorated<T, Tracking>;
