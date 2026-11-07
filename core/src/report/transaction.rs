use jiff::civil::Date;

use crate::syntax::ClearState;

use super::{
    account::Account,
    eval::{Amount, SingleAmount},
};

/// Evaluated transaction, already processed to have right balance.
// TODO: Rename it to EvaluatedTxn?
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Transaction<'ctx> {
    pub date: Date,
    /// Payee and clear state of the transaction itself.
    pub(crate) details: &'ctx Details<'ctx>,
    // Posting in the transaction.
    // Note this MUST be a Box instead of &[Posting],
    // as Posting is a [Drop] and we can't skip calling Drop,
    // otherwise we leave allocated memory for Amount HashMap.
    pub postings: bumpalo::boxed::Box<'ctx, [Posting<'ctx>]>,
}

/// Evaluated posting of the transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Posting<'ctx> {
    /// Account of the posting.
    pub account: Account<'ctx>,

    /// Payee and clear state of the posting. Shared with the enclosing
    /// transaction unless the posting overrides either.
    pub(crate) details: &'ctx Details<'ctx>,

    /// Amount of the posting described in the Ledger.
    // Note this is not PostingAmount,
    // as deduced posting may have non-single commodity amount.
    pub amount: Amount<'ctx>,

    /// Amount of the posting in cost basis.
    /// Some time this is useful for a few use cases:
    /// - To balance within the transaction, we prefer this amount.
    pub converted_amount: Option<SingleAmount<'ctx>>,
}


/// Descriptive fields of a [`Transaction`] or a [`Posting`], which the
/// reports show and filter on but the balance doesn't need.
///
/// They are kept behind a reference so that the postings, which most queries
/// scan, stay small. A posting that overrides none of them shares the one of
/// its transaction.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Details<'ctx> {
    pub payee: &'ctx str,
    pub clear_state: ClearState,
}

impl<'ctx> Transaction<'ctx> {
    /// Payee of the transaction.
    pub fn payee(&self) -> &'ctx str {
        self.details.payee
    }

    /// Clear state of the transaction itself.
    pub fn clear_state(&self) -> ClearState {
        self.details.clear_state
    }
}

impl<'ctx> Posting<'ctx> {
    /// Payee of the posting: the `; Payee:` metadata if given, otherwise the
    /// payee of the enclosing transaction.
    pub fn payee(&self) -> &'ctx str {
        self.details.payee
    }

    /// Clear state of the posting. A posting without its own mark takes the
    /// state of the enclosing transaction.
    pub fn clear_state(&self) -> ClearState {
        self.details.clear_state
    }
}
