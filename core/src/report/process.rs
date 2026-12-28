use std::borrow::Borrow;
use std::path::PathBuf;

use crate::{load, syntax};

use super::balance::Balance;
use super::book_keeping::{self, BookKeepError};
use super::context::ReportContext;
use super::error::{self, ReportError};
use super::price_db::PriceRepositoryBuilder;
use super::query::Ledger;
use super::transaction::Transaction;

/// Options to control process behavior.
#[derive(Debug, Default)]
// TODO: non_exhaustive
pub struct ProcessOptions {
    /// Path to the price DB file.
    pub price_db_path: Option<PathBuf>,
}

/// Takes the loader, and gives back the all read transactions.
/// Also returns the computed balance, as a side-artifact.
/// Usually this needs to be reordered, so just returning a `Vec`.
pub fn process<'ctx, L, F>(
    ctx: &mut ReportContext<'ctx>,
    loader: L,
    options: &ProcessOptions,
) -> Result<Ledger<'ctx>, ReportError>
where
    L: Borrow<load::Loader<F>>,
    F: load::FileSystem,
{
    let mut accum = ProcessAccumulator::new();
    loader.borrow().load(|path, pctx, entry| {
        accum.process(ctx, entry).map_err(|berr| {
            ReportError::BookKeep(
                berr,
                error::ErrorContext::new(
                    loader.borrow().error_style().clone(),
                    path.to_owned(),
                    pctx,
                ),
            )
        })
    })?;
    ctx.account_tree.construct(&ctx.accounts);
    if let Some(price_db_path) = options.price_db_path.as_deref() {
        accum
            .price_repos
            .load_price_db(ctx, loader.borrow().filesystem(), price_db_path)?;
    }
    Ok(Ledger {
        arena: ctx.arena,
        transactions: accum.txns,
        date_sorted_txns: None,
        raw_balance: accum.balance,
        price_repos: accum.price_repos.build(),
    })
}

struct ProcessAccumulator<'ctx> {
    balance: Balance<'ctx>,
    txns: Vec<Transaction<'ctx>>,
    price_repos: PriceRepositoryBuilder<'ctx>,
}

impl<'ctx> ProcessAccumulator<'ctx> {
    fn new() -> Self {
        Self {
            balance: Balance::default(),
            txns: Vec::new(),
            price_repos: PriceRepositoryBuilder::default(),
        }
    }

    fn process(
        &mut self,
        ctx: &mut ReportContext<'ctx>,
        entry: &syntax::tracked::LedgerEntry,
    ) -> Result<(), BookKeepError> {
        match &entry.statement {
            syntax::LedgerStatement::Txn(txn) => {
                self.txns.push(book_keeping::add_transaction(
                    ctx,
                    &mut self.price_repos,
                    &mut self.balance,
                    txn,
                )?);
                Ok(())
            }
            syntax::LedgerStatement::Account(account) => process_account(ctx, account),
            syntax::LedgerStatement::Commodity(commodity) => process_commodity(ctx, commodity),
            _ => Ok(()),
        }
    }
}

pub fn process_account<'ctx>(
    ctx: &mut ReportContext<'ctx>,
    account: &syntax::tracked::AccountDeclaration<'_>,
) -> Result<(), BookKeepError> {
    let canonical = ctx.accounts.ensure(&account.name);
    for ad in &account.details {
        if let syntax::AccountDetail::Alias(alias) = ad {
            ctx.accounts
                .register_alias(alias.as_undecorated(), canonical)
                .map_err(|_| {
                    BookKeepError::InvalidAccountAlias(
                        alias.as_undecorated().to_string(),
                        alias.span(),
                    )
                })?;
        }
    }
    Ok(())
}

fn process_commodity<'ctx>(
    ctx: &mut ReportContext<'ctx>,
    commodity: &syntax::tracked::CommodityDeclaration<'_>,
) -> Result<(), BookKeepError> {
    let canonical = ctx.commodities.ensure(&commodity.name);
    // Aliases must be registered first, as format can use an alias declared after that.
    for cd in &commodity.details {
        if let syntax::CommodityDetail::Alias(alias) = cd {
            ctx.commodities
                .register_alias(alias.as_undecorated(), canonical)
                .map_err(|_| {
                    BookKeepError::InvalidCommodityAlias(
                        alias.as_undecorated().to_string(),
                        alias.span(),
                    )
                })?;
        }
    }
    for cd in &commodity.details {
        if let syntax::CommodityDetail::Format(format_amount) = cd {
            let name = &format_amount.commodity;
            if name.is_empty() {
                return Err(BookKeepError::CommodityFormatWithoutCommodity(
                    commodity.name.to_string(),
                ));
            }
            if ctx.commodities.resolve(name) != Some(canonical) {
                return Err(BookKeepError::CommodityFormatMismatch {
                    declared: commodity.name.to_string(),
                    format: name.to_string(),
                });
            }
            ctx.commodities.set_format(canonical, format_amount.value);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    use std::path::Path;

    use assert_matches::assert_matches;
    use bumpalo::Bump;
    use maplit::hashmap;
    use rstest::rstest;

    use super::super::account::{AccountAggregate, AccountTreeKey};

    use crate::syntax::tracked::TrackedSpan;

    #[test]
    fn process_constructs_account_tree() {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let input =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/report/multi_commodity.ledger");

        let _ = process(
            &mut ctx,
            load::new_loader(input),
            &ProcessOptions::default(),
        )
        .unwrap();

        let parent = ctx.account_aggregate("Assets:Banks").unwrap();
        let child1 = ctx.account_aggregate("Assets:Banks:Swiss Bank").unwrap();
        let child2 = ctx.account_aggregate("Assets:Banks:あおによし").unwrap();
        assert_matches!(parent, AccountAggregate::Ancestor(_));
        assert_matches!(child1, AccountAggregate::Account(_));
        assert_matches!(child2, AccountAggregate::Account(_));
        let children: &[_] = &[child1, child2];

        assert_eq!(Some(children), ctx.account_tree.children(parent));
        assert_eq!(
            Some(AccountTreeKey::Descendant(parent)),
            ctx.account_tree.parent(child1)
        );
    }

    fn process_str(content: &str) -> Result<(), BookKeepError> {
        let arena = Bump::new();
        let mut ctx = ReportContext::new(&arena);
        let path = PathBuf::from("path/to/file.ledger");
        let fs = load::FakeFileSystem::from(hashmap! {
            path.clone() => content.as_bytes().to_vec(),
        });
        match process(
            &mut ctx,
            load::Loader::new(path, fs),
            &ProcessOptions::default(),
        ) {
            Ok(_) => Ok(()),
            Err(ReportError::BookKeep(err, _)) => Err(err),
            Err(err) => panic!("unexpected error: {err:?}"),
        }
    }

    #[rstest]
    #[case::same_commodity("commodity Foo\n    format 100.00 Foo\n")]
    #[case::alias("commodity Foo\n    alias F\n    format 100.00 F\n")]
    #[case::alias_after_format("commodity Foo\n    format 100.00 F\n    alias F\n")]
    fn process_accepts_commodity_format(#[case] content: &str) {
        assert_eq!(Ok(()), process_str(content));
    }

    #[rstest]
    #[case::unknown_commodity("commodity Foo\n    format 100.00 Bar\n")]
    #[case::known_commodity("commodity Bar\ncommodity Foo\n    format 100.00 Bar\n")]
    fn process_fails_on_commodity_format_mismatch(#[case] content: &str) {
        assert_eq!(
            Err(BookKeepError::CommodityFormatMismatch {
                declared: "Foo".to_string(),
                format: "Bar".to_string(),
            }),
            process_str(content)
        );
    }

    #[test]
    fn process_fails_on_commodity_format_without_commodity() {
        assert_eq!(
            Err(BookKeepError::CommodityFormatWithoutCommodity(
                "Foo".to_string()
            )),
            process_str("commodity Foo\n    format 100.00\n")
        );
    }

    #[test]
    fn process_fails_on_occupied_account_alias() {
        let input = "account Foo\n\naccount Bar\n    alias Baz\n    alias Foo  \n";

        assert_eq!(
            Err(BookKeepError::InvalidAccountAlias(
                "Foo".to_string(),
                TrackedSpan::new(49..52)
            )),
            process_str(input)
        );
    }

    #[test]
    fn process_fails_on_occupied_commodity_alias() {
        assert_eq!(
            Err(BookKeepError::InvalidCommodityAlias(
                "Bar".to_string(),
                TrackedSpan::new(38..41)
            )),
            process_str("commodity Bar\ncommodity Foo\n    alias Bar\n")
        );
    }
}
