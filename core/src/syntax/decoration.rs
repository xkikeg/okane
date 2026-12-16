//! Module decoration defines the trait,
//! which describes the extra information attached to [crate::syntax] data.

use std::fmt::Debug;

use bounded_static::{IntoBoundedStatic, ToBoundedStatic};
use derive_where::derive_where;

/// Decoration associates the extra information attached to
/// [Transaction][super::Transaction] or any other [crate::syntax] data.
/// See [super::plain] or [super::tracked] for implementations.
///
/// The information is held as [`Decoration::Span`] in [`Decorated`].
/// As `Span` doesn't depend on the lifetime of the syntax types,
/// they stay covariant over it: `Transaction<'static, Deco>` can be used
/// as `Transaction<'i, Deco>`.
pub trait Decoration: Sized + 'static {
    /// Extra information attached to each decorated value.
    type Span: Debug + PartialEq + Eq + Clone;

    fn decorate_parser<PIn, I, O, E>(parser: PIn) -> impl winnow::Parser<I, Decorated<O, Self>, E>
    where
        I: winnow::stream::Stream + winnow::stream::Location,
        PIn: winnow::Parser<I, O, E>;
}

/// Value `T` with the extra information given by the [`Decoration`].
#[derive_where(Debug, PartialEq, Eq, Clone; T)]
pub struct Decorated<T, Deco: Decoration> {
    value: T,
    span: Deco::Span,
}

impl<T, Deco: Decoration> Decorated<T, Deco> {
    /// Wraps the value with the given span.
    pub fn new(value: T, span: Deco::Span) -> Self {
        Self { value, span }
    }

    /// Returns the undecorated value.
    pub fn as_undecorated(&self) -> &T {
        &self.value
    }

    /// Returns the span of the value.
    pub fn span(&self) -> Deco::Span {
        self.span.clone()
    }

    /// Returns the undecorated value, dropping the span.
    pub fn into_undecorated(self) -> T {
        self.value
    }
}

impl<T> From<T> for Decorated<T, super::plain::Ident> {
    fn from(value: T) -> Self {
        Self::new(value, ())
    }
}

impl<T, Deco> ToBoundedStatic for Decorated<T, Deco>
where
    T: ToBoundedStatic,
    Deco: Decoration,
{
    type Static = Decorated<T::Static, Deco>;

    fn to_static(&self) -> Self::Static {
        Decorated::new(self.value.to_static(), self.span.clone())
    }
}

impl<T, Deco> IntoBoundedStatic for Decorated<T, Deco>
where
    T: IntoBoundedStatic,
    Deco: Decoration,
{
    type Static = Decorated<T::Static, Deco>;

    fn into_static(self) -> Self::Static {
        Decorated::new(self.value.into_static(), self.span)
    }
}
