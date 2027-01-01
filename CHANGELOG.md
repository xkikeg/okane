# Change Log

## [Unreleased] - ReleaseDate

### Added

* `import` config accepts `format.has_header`. Set it to `false` to import a CSV without a header
  row, with `format.fields` given by column number (https://github.com/xkikeg/okane/issues/239).
* `balance`, `register` and `ui` take `--filter EXPR`, a [CEL](https://cel.dev/) expression
  evaluated per posting; only postings it accepts are reported. The expression sees the posting's
  `date`, `payee`, `state` and `account`, and the enclosing `transaction` (alias `t`) with its
  `postings`, e.g. `--filter 't.postings.exists(p, p.account.startsWith("Expenses:Travel"))'`. Use
  `date("2024-01-31")` to compare dates. `tags` is a `map<string, string>` of the transaction's
  tags (including `apply tag`) overlaid by the posting's own, so `--filter '"business" in tags'` or
  `--filter 'tags[?"trip"].orValue("") == "kyoto"'` select by tag. `amount` is the posting amount,
  comparable with `amount("100 JPY")`; amounts are only partially ordered, so ordering two amounts
  that depend on exchange rates, such as `100 JPY` and `1 USD`, is an error. Wrap either side with
  `partial()`, as in `partial(amount) < amount("100 JPY")`, to reject such postings instead, or
  convert the amount first with `convert(amount, "JPY")`, which takes the rate as of the
  transaction date, or as of the date given as its third argument. The CEL strings extension
  (`lowerAscii()`, `split()`, ...) is available. It can also be set as `filter` in the config file,
  in `[report]` or in a command's own table (https://github.com/xkikeg/okane/issues/619).
* `okane-core`: `RegisterQuery` and `BalanceQuery` take an optional `&PostingFilter`, and gain a
  lifetime parameter for it.

### Changed

* `-X` / `--exchange` with the up-to-date conversion (the default) now converts at the day before
  `--end` when `--end` is given without `--today`, so that a report ending in the past is valued as
  of its last day. This changes the output of existing commands passing `--end` without `--today`:
  they used to convert at the current date. Pass `--today` with the current date explicitly to get
  the previous result. `ui` follows the same rule, including when `--end` is changed in the `.` form
  (https://github.com/xkikeg/okane/issues/675).
* `okane-core`: `report::Posting::payee` is now a method rather than a field, and `Posting` and
  `Transaction` gain `payee()` and `clear_state()`. They are kept out of line, which keeps a
  `Posting` smaller than before.
* `okane-core` syntax types are now covariant over their lifetime, so e.g. a
  `plain::Transaction<'static>` can be used as a `plain::Transaction<'i>`.
  Breaking: decorated fields (`Transaction::posts`, `Posting::account` and `balance`,
  `PostingAmount::amount` and `cost`, `Lot::price`) are now `decoration::Decorated<T, Deco>`
  for both decorations, replacing the `Decoration::Decorated<T>` associated type, under which
  `plain` fields were the bare `T`. Wrap plain values with `.into()` / `Decorated::from`, and
  read them with `as_undecorated()`. `tracked::Tracked<T>` is now an alias of
  `Decorated<T, Tracking>`. The `AsUndecorated` trait is removed: `as_undecorated()` is now a
  method of `Decorated`.
* Errors on an `account` or `commodity` `alias` which is already registered now point at the alias,
  instead of the entire directive ([#189](https://github.com/xkikeg/okane/issues/189)).
  Breaking: `okane-core` `AccountDeclaration`, `AccountDetail`, `CommodityDeclaration` and
  `CommodityDetail` now take the `Decoration` type parameter, and their `Alias` holds
  `decoration::Decorated<Cow<str>, Deco>`.
* `okane-core` uses [jiff](https://crates.io/crates/jiff) instead of chrono, which is no longer
  maintained: dates are `jiff::civil::Date`, `PriceDBEntry::datetime` is `jiff::civil::DateTime`.
* Lot price now takes a bare amount only, as Ledger does. An expression such as
  `{(1000.00/10 USD)}` is now a parse error, as it is not supported yet
  (https://github.com/xkikeg/okane/issues/143).
* `import`: `date` formats in the import config, and Viseca statement dates, are read by
  `jiff::fmt::strtime`. A two-digit year (`%y`) is now 1969-2068, as POSIX specifies, where
  chrono read it as 1970-2069.
* `okane-core` no longer depends on bounded-static: its types don't implement
  `ToBoundedStatic` / `IntoBoundedStatic` anymore. `PrettyDecimal` comes from pretty_decimal 0.4
  (was 0.3).
* `okane-core` `Amount` never holds a zero value: a commodity summing, rounding or multiplying
  to zero is dropped. `register` running totals no longer list `0 USD` for every commodity
  seen so far, and balances converted to zero print `0`. A single-commodity expression keeps its
  commodity even when zero, as the new `Evaluated::Single`, so `= 0 USD` and `= (10 USD - 10 USD)`
  still assert only USD. Breaking: `Amount::is_absolute_zero` and `Amount::remove_zero_entries`
  are removed; use `Amount::is_zero`.
* `okane-core` `load::FileSystem` is now sealed, as it's only meant for `ProdFileSystem` and
  `FakeFileSystem`. Breaking: it can't be implemented outside of the crate, and its methods are no
  longer public.
* Breaking: `okane-core` `ConversionStrategy::UpToDate` field `today` is renamed to `as_of`, as it's
  the date to value the amounts at, not necessarily the current date.
* Reports (`balance`, `register`, `ui`) now reject a transaction or posting that has the same tag
  twice, such as `; :trip:` and `; trip: Kyoto`, and an `end apply tag` without an `apply tag`.
  A tag may still be given again in an inner scope, which then wins, as in Ledger: a posting tag
  over its transaction's, a transaction tag over an `apply tag`, and an inner `apply tag` over an
  outer one (https://github.com/xkikeg/okane/issues/619).
* `okane-core`: `report::Transaction::tags()` and `report::Posting::tags()` return the tags in
  effect, as a `TagSet`.

### Removed

* Release archives are no longer built for Intel Macs (`x86_64-apple-darwin`). Build okane from
  source with `cargo install okane` there. Apple silicon archives are still available.

### Fixed

* `commodity` directive now fails when its `format` uses a different commodity or none
  ([#234](https://github.com/xkikeg/okane/issues/234)).
* A transaction where one commodity sums (or rounds) to zero and another is left over, such as
  `10 USD`, `-10 USD`, `5 EUR`, now fails as unbalanced instead of panicking with division by
  zero.
* Parse errors in a posting now point at the wrong part, such as the lot date, cost or balance,
  instead of reporting "invalid metadata section of the posting" at the amount. An invalid effective
  date is also reported as such, where the error had no message.
* An invalid line in an `account` or `commodity` directive, such as `alais Foo` or `format foo`, now
  fails with an error telling what is wrong, instead of "invalid no matching syntax".
* A Ledger file ending with a transaction without a newline at the end of the file is now accepted.
* A file that includes itself, directly or via other files, such as `include *.ledger` matching
  the including file, now fails with an error instead of crashing with stack overflow. Including
  the same file twice from different files still works. The error is the new
  `load::LoadError::IncludeCycle` in `okane-core`.

## [0.22.0] - 2026-12-07

### Added

* Flag defaults can be set in config files: the user config `$XDG_CONFIG_HOME/okane/config.toml`
  (`~/.config/okane/config.toml` when unset, `%APPDATA%\okane\config.toml` on Windows) and the
  nearest `okane.toml` from the current directory up to the home directory. Each key is a long flag
  name, `[report]` is shared by `balance`, `register` and `ui`, and the top-level `source` names the
  Ledger file. `OKANE_CONFIG` reads a given file instead, and `--no-config` reads none
  (https://github.com/xkikeg/okane/issues/611).
* `accounts`, `tags`, `balance`, `register` and `ui` take the Ledger file with `-f` / `--file`.
* `--up-to-date` turns off `historical = true` set in a config file.
* The TUI register screen can now be searched, with the same keys as the balance screen: `/`
  (then `n` / `N`) and `C-s` / `C-r` match the payee or the date as shown, so `/2024-03` jumps to
  March. The register remembers its own last pattern for `C-s` / `C-r`, separately from the balance
  screen's (https://github.com/xkikeg/okane/issues/608).

### Changed

* `register` now sorts transactions by date by default (`--sort=date`). Pass `--sort=original` to
  keep the order they appear in the files, the previous default.
* `balance` and `register` take the Ledger file with `-f` / `--file`, and their arguments are all
  account patterns. Passing the file as the first argument still works when neither `--file` nor
  `source` in the config is given, but prints a deprecation warning.
* `okane import` now takes the import rules YAML with `--rules` / `-r`. The old `--config` / `-c`
  still works but prints a deprecation warning, and will be removed in a later release, freeing
  `--config` for the planned okane config file (https://github.com/xkikeg/okane/issues/611).
* In the TUI, `C-f` / `PgDn` and `C-b` / `PgUp` now turn the page instead of moving the cursor a
  screenful: paging down shows the next screenful with the cursor on its top line, paging up the
  previous one with the cursor on its bottom line. Previously the cursor moved a page while the
  window followed it, so the first press from the top of a screen scrolled a single line. A turn
  keeps two rows of the page it leaves, so there is always something on the new screen to recognise
  — the same overlap Emacs keeps.
* The TUI no longer writes `+N more` / `+N above` over the amounts on the top and bottom rows of a
  table, which cost a real value on every scroll to say something the reader could already see. An
  account or entry whose lines run past the bottom of the body now says so with a `…` in the
  account / payee column, in the colour the sticky account label already uses at the other edge.
* Core: `syntax::expr::Amount::try_from(&str)` now takes the commodity after the value only, as a
  posting does (`100 JPY`, not `JPY 100`). The new `parse::amount_with_prefix_commodity` still
  takes either side, for sources such as CSV files to import.

### Fixed

* A parse error at the very end of the input, such as a file ending in `Expenses:Food  (10 JPY +`,
  no longer hangs okane while it builds the error message.

## [0.21.1] - 2026-08-20

### Added

* Release archives are now built for 64-bit ARM Linux (`aarch64-unknown-linux-musl`) as well, so
  that Raspberry Pi and arm64 cloud hosts no longer have to build okane from source
  (https://github.com/xkikeg/okane/pull/559).
* Release archives are now built against glibc (`x86_64-unknown-linux-gnu`,
  `aarch64-unknown-linux-gnu`) next to the musl ones (https://github.com/xkikeg/okane/pull/562).
  musl's allocator makes the static binaries 1.2-1.5x slower on the report path, so glibc users
  are better served by a glibc archive; `cargo binstall` picks the one matching the host
  automatically. The musl archives stay for Alpine, for older distributions, and for anyone wanting
  a fully static binary.

## [0.21.0] - 2026-08-19

### Added

* Release archives now ship a `THIRD-PARTY-LICENSES.html`, generated by
  [cargo-about](https://github.com/EmbarkStudios/cargo-about), holding the license text of every
  crate linked into the binary of that archive. This makes the archives redistributable on their
  own, without having to reconstruct the dependency licenses from the source tree.
* CLI: Added `tags` command, listing all tags in the file, sorted and deduped (https://github.com/xkikeg/okane/pull/523). Pass `--values` to print `key: value` pairs instead of the keys alone.
* CLI: `ui` balance can now be shown as an account tree (https://github.com/xkikeg/okane/pull/488).
  `t` toggles between the flat list of posted accounts and the tree, where a parent carries the
  total of its whole subtree; `space` folds or unfolds the selected account and `x` does the same
  for every account. `Enter` drills into the register of the selected account alone in the flat
  view, and of the account with all of its descendants in the tree. The view mode and the fold
  state survive a reload.
* CLI: `ui` can now reload the ledger from disk with `r` or `F5`
  (https://github.com/xkikeg/okane/pull/485), so edits show up without restarting the session. The
  selection, search and open register are kept across the reload. A reload that fails leaves the
  previous report on screen and reports the failure in a scrollable modal, from which `r` / `F5`
  retries.
* CLI: `ui` can now change the query options without leaving the session
  (https://github.com/xkikeg/okane/issues/551). `.` opens a form over `-X` / `--exchange`,
  `--historical`, `--start`, `--end` and `--price-db`; `Enter` applies it and the report is
  recomputed with your selection, tree state, search and open register kept. Changing only the
  query re-runs it against the data already in memory; a new `--price-db` re-reads the file, since
  the rates are read while book-keeping. Whichever options are in effect are named in the status
  bar, and options that cannot be run (a commodity the file never mentions, a date that does not
  parse) are refused without disturbing the report on screen.
* CLI: `ui` balance now opens with a `(total)` row holding the balance of every account combined
  (https://github.com/xkikeg/okane/pull/549). It is the first row of both views — in the tree it is
  the tree's own root, above the top-level accounts — and `Enter` on it drills into the register of
  the whole ledger. It is never foldable, so the total stays on screen.
* CLI: `import` config accepts a `charge_account` field, setting where charges and hidden-fee
  spreads are posted (https://github.com/xkikeg/okane/issues/287). It defaults to the
  `Expenses:Commissions` account used so far, and can name any account — an asset account, for
  instance, when the "charge" is really a cashback or a point reward.
* Core: Added `report::BalanceTree` and `report::BalanceTreeNode`, arranging a `Balance` into the
  account hierarchy (https://github.com/xkikeg/okane/pull/510). Each node carries its own posted
  amount, the rolled-up subtree total, its depth and the index range spanning its subtree; the
  nodes are stored in one vector that is at once alphabetical and a pre-order flattening of the
  tree.
* Core: Added `report::AccountFilter::descendants_of`, matching an account together with every
  account nested under it (https://github.com/xkikeg/okane/pull/503).

### Changed

* Both: Minimum supported Rust version is now **1.89.0** (https://github.com/xkikeg/okane/pull/510).
* CLI: `ui` no longer spends its bottom line listing every key. `?` (or `F1`) opens a scrollable
  help popup with the bindings of the screen you are on, and the bottom line now says where the
  selection is — `Account 3/57` on balance, `Register 12/40` on the register — with a dim `? help`
  at its far end. `Esc`, `Enter`, `q` or `?` close the help.
* CLI: `ui` reload errors are now shown in color instead of plain text (https://github.com/xkikeg/okane/issues/489).
* CLI: `ui` balance and register tables now draw one table row per amount line, so a
  multi-commodity account is never clipped and every one of its lines can be scrolled to
  (https://github.com/xkikeg/okane/issues/513). `↑`/`↓` walk lines and the new `J`/`K` jump a whole
  account or register entry. An account whose name has scrolled off the top of the body has it
  redrawn on the top line in color, and one cut by either edge says how much is hidden with
  `+N above` / `+N more`. A terminal too short to hold a single row now says so instead of showing
  an empty table.
* CLI: `ui` register rendering is now proportional to the visible window instead of the whole
  register (https://github.com/xkikeg/okane/pull/505), so scrolling stays responsive on large
  ledgers.
* CLI: `import` no longer rejects a CSV whose header repeats a column name, as long as the
  duplicated name is never referenced by the config (https://github.com/xkikeg/okane/pull/524).
  A reference to a duplicated column is still an error, reported when it is resolved.
* Core: `syntax::LedgerEntry` is now a struct pairing a `syntax::Separation` with the new
  `syntax::LedgerStatement` enum, which holds the variants `LedgerEntry` used to have.
  `Separation` records whether a blank line preceded the entry in the source
  (https://github.com/xkikeg/okane/pull/525).
* Core/CLI: formatting now reproduces the blank lines of the source instead of putting one between
  every entry. A comment written directly above a transaction stays attached to it, runs of
  `apply tag` / `include` directives stay grouped, and the spurious blank line at end of file is gone.
* Core: `account` and `commodity` aliases may now be declared more than once
  (https://github.com/xkikeg/okane/pull/484), which a Ledger context reused across files relies on.
* Core: `syntax::Metadata::Comment` may now hold a multi-line comment, and prints as one
  (https://github.com/xkikeg/okane/pull/527).
* Core: Removed `report::Balance::from_map`; use `Balance::from_iter`, which now drops zero entries
  like `add_amount` does, instead of storing the given map as-is
  (https://github.com/xkikeg/okane/pull/504).
* Core: Removed `ConfigResolver` from the public API, inlining it into `DisplayContext`
  (https://github.com/xkikeg/okane/pull/536).
* Both: Release binaries are now built with `codegen-units = 1`
  (https://github.com/xkikeg/okane/pull/540), trading build time for codegen quality, and the
  register hot loop got its small cross-module calls inlined
  (https://github.com/xkikeg/okane/pull/539).
* CLI: import config is now parsed with [`ya`](https://crates.io/crates/ya) instead of the
  unmaintained `serde_yaml`, dropping the `unsafe-libyaml` dependency. Config errors now point at
  the offending source line, and config files must be valid UTF-8 (a leading BOM is still
  accepted).

### Fixed

* CLI: `import` no longer leaves a CSV transaction unbalanced when it has a `charge` but no
  currency conversion (https://github.com/xkikeg/okane/pull/490). The charge is now folded into the
  destination amount, instead of being left to the `Equity:Adjustments` fallback.
* CLI: `ui` no longer exits when a register cannot be loaded — `-X` without `--historical` is
  unsupported for the register query (https://github.com/xkikeg/okane/issues/313), and pressing
  `Enter` under it used to take the whole session down. It is now a footer notice, like every other
  failure that leaves the report intact.

## [0.20.0] - 2026-06-24

### Added

* Core: Added native register API (https://github.com/xkikeg/okane/pull/410).
    * This allowed querying register with cumulative balance, instead of postings.
    * Note `postings()` API is removed (https://github.com/xkikeg/okane/pull/436).
* CLI: Adedd report TUI mode (https://github.com/xkikeg/okane/pull/421, https://github.com/xkikeg/okane/pull/423, https://github.com/xkikeg/okane/pull/453, https://github.com/xkikeg/okane/pull/454).
* CLI: Added interactive import (https://github.com/xkikeg/okane/pull/455).

### Changed

* Core: Exposed `AccountFilter` as API (https://github.com/xkikeg/okane/pull/435).
* CLI: register / balance accepts regex account filter by default (https://github.com/xkikeg/okane/pull/437).

### Fixed

* Core: Improved performance on [`Amount`] Add/Sub implementation (https://github.com/xkikeg/okane/pull/419).
* Core/CLI: accounts API and command returns accounts considering aliases (https://github.com/xkikeg/okane/pull/459).

## [0.19.0] - 2026-03-28

### Fixed

* CLI: Prints original rate ticker in reverse order (https://github.com/xkikeg/okane/pull/366).
* CLI: Prints payee on `import` warning log properly (https://github.com/xkikeg/okane/pull/359).
* Core: Fixed to allow comment in price DB (https://github.com/xkikeg/okane/pull/348).

## [0.18.0] - 2026-01-30

### Added

* CLI: Now `import` supports tsv file (https://github.com/xkikeg/okane/pull/302).
* CLI: `balance` and `register` supports `--current` flag (https://github.com/xkikeg/okane/pull/312).
* Core: Improved error message for report API (https://github.com/xkikeg/okane/pull/316, https://github.com/xkikeg/okane/pull/318).
* CLI: Now `import` config supports `template` field (https://github.com/xkikeg/okane/pull/326). \
  This clarifies the config is only meant for template, not a final config for `import`.

### Changed

* Both: Updated to edition 2024, minimum version 1.86 (https://github.com/xkikeg/okane/pull/309).
* Core: Renamed `UpToDate` strategy field (https://github.com/xkikeg/okane/pull/315).
* Core: `report::Amount` now uses `BTreeMap` under the hood (https://github.com/xkikeg/okane/pull/317).
* CLI: Changed `okane --version` to return a long version (https://github.com/xkikeg/okane/pull/285).
* CLI: Introduced `format.file_type` (https://github.com/xkikeg/okane/pull/329). \
  Now you **need** to specify `format.file_type` to `ISO_CAMT053` or `VISECA` for corresponding formats. \
  CSV and TSV files are still automatically inferred, however, user can also set the config value to `CSV` / `TSV` if they want.
* CLI: Made all module private (https://github.com/xkikeg/okane/pull/332).
* Core: Reordered `*Amount` method args (https://github.com/xkikeg/okane/pull/337).
* CLI: Viseca format supports transaction without category (https://github.com/xkikeg/okane/pull/341).
* Core: `Balance::get` to accept `Account` value, not `&Account` reference (https://github.com/xkikeg/okane/pull/344).
* Core: Added new APIs `Balance::{into,from}_map` (https://github.com/xkikeg/okane/pull/345).
* Core: Added `Balance::from_iter`, repurposed `Balance::from_values` (https://github.com/xkikeg/okane/pull/346).

### Fixed

* CLI: Revert warning logs on unmatched transaction import (https://github.com/xkikeg/okane/pull/322).
* Other: Fixed bug in syntax documentation (https://github.com/xkikeg/okane/pull/325).
* Both: Fixed amount printing on negative amount with multi commodities (https://github.com/xkikeg/okane/pull/334).

## [0.17.0] - 2025-12-25

### Added

* CLI: import balances posting (https://github.com/xkikeg/okane/pull/288).

### Changed

* CLI: Supports more ISO Camt053 related to `<AmtDtls>` (https://github.com/xkikeg/okane/pull/290).
* CLI: Removed duplciated integration test (https://github.com/xkikeg/okane/pull/293).
* CLI: Added `commodity` matcher (https://github.com/xkikeg/okane/pull/301, https://github.com/xkikeg/okane/pull/303).
* CLI: Supports `secondary_commodity` matcher for all formats (https://github.com/xkikeg/okane/pull/296, https://github.com/xkikeg/okane/pull/297).
* CLI: Added hidden fee support (https://github.com/xkikeg/okane/pull/298).

### Fixed

* meta: Add clippy CI (https://github.com/xkikeg/okane/pull/286).
* CLI: refactored extract logic (https://github.com/xkikeg/okane/pull/292, https://github.com/xkikeg/okane/pull/295).

## [0.16.0] - 2025-11-02

### Added

* CLI: CSV import can have `code` column (https://github.com/xkikeg/okane/pull/270).

### Changed

* Core: Removed `PrettyDecimal`, now published as independent crate (https://github.com/xkikeg/okane/pull/258).
* Core: Use dunce filepath canonicalization for clearer path on Windows (https://github.com/xkikeg/okane/pull/272).
* CLI: Renamed `format.commodity` option into `output.commodity` (https://github.com/xkikeg/okane/pull/260). \
  This allows emitting comma separated decimal on `import` command as well.
* CLI: Factored out `OneBasedIndex` as a separate crate (https://github.com/xkikeg/okane/pull/265). \
  Now it's https://crates.io/crates/one-based.
* Core: Use dense commodty for performance (https://github.com/xkikeg/okane/pull/280).

### Fixed

* CLI: Enabled LTO on release build (https://github.com/xkikeg/okane/pull/261).
* Core: Allow double-alias (https://github.com/xkikeg/okane/pull/274).
* CLI: Fixed `import` on Windows (https://github.com/xkikeg/okane/pull/276).

## [0.15.0] - 2025-06-19

### Added

* Improved error message on `balance` (https://github.com/xkikeg/okane/pull/246).
* Added `import` option to rename commodity (https://github.com/xkikeg/okane/pull/253).

### Fixed

* Test fix on Windows (https://github.com/xkikeg/okane/pull/247).
* Fixed a bug in PrettyDecimal crashing in comma3dot mode with fraction (https://github.com/xkikeg/okane/pull/249).

## [0.14.0] - 2025-04-08

### Added

* `balance` supports commodity conversion.
    * https://github.com/xkikeg/okane/pull/201
    * and a few other PRs.
* `eval` command to try commodity conversion (https://github.com/xkikeg/okane/pull/210).
* Tool supports glob include.
    * https://github.com/xkikeg/okane/pull/205
    * https://github.com/xkikeg/okane/pull/224
    * https://github.com/xkikeg/okane/pull/237

### Changed

* Print some errors in more friendly manner (https://github.com/xkikeg/okane/pull/213).
* `import` emits debits earlier than credits (https://github.com/xkikeg/okane/pull/228).
* `import` applies commodity conversion by default under certain conditions (https://github.com/xkikeg/okane/pull/199).
* `import` supports more variants for ISO Camt053 files (https://github.com/xkikeg/okane/pull/197).
* `import` emits Ledger comment out of CSV note field (https://github.com/xkikeg/okane/pull/192).

### Fixed

* Fixed the issue with non ASCII accounts (https://github.com/xkikeg/okane/pull/221).
* Rejects the commodity rate the same as the main amount (https://github.com/xkikeg/okane/pull/217).
* `import` correctly emits exchange rate for the charges (https://github.com/xkikeg/okane/pull/198).

## [0.13.0] - 2024-10-28

### Added

* Added positional tracking to `syntax` types (https://github.com/xkikeg/okane/pull/183).
* Supported int column index for template field (https://github.com/xkikeg/okane/pull/191).

### Changed

* **IMPORTANT** Use 1-based index for CSV columns (https://github.com/xkikeg/okane/pull/190).
* Enhanced error message on semantic errors (https://github.com/xkikeg/okane/pull/186).
* Renamed `repl` module to `syntax` (https://github.com/xkikeg/okane/pull/184).
* Removed `datamodel` module (https://github.com/xkikeg/okane/pull/181, https://github.com/xkikeg/okane/pull/182).

### Fixed

## [0.12.0] - 2024-09-03

### Added

* Supported commission / charge in CSV import (https://github.com/xkikeg/okane/pull/168).

### Changed

* Changed to correctly assert the in-transaction balance (https://github.com/xkikeg/okane/pull/176).

### Fixed

* Fixed minor lifetime fix (https://github.com/xkikeg/okane/pull/170).
* Fixed memory leak in `okane_core::report::process` (https://github.com/xkikeg/okane/pull/172).
* Fixed balance deduction logic with balance assertion (https://github.com/xkikeg/okane/pull/173).
* Fixed internal logic to avoid future potential inconsistency (https://github.com/xkikeg/okane/pull/177).

## [0.11.0] - 2024-08-07

### Added

* Supported account / commodity aliases (https://github.com/xkikeg/okane/pull/157).
* Supported CSV with $ prefixed amount (https://github.com/xkikeg/okane/pull/159).
* Supported template field in CSV import (https://github.com/xkikeg/okane/pull/163).
* Supported ISO Camt053 2019 edition (https://github.com/xkikeg/okane/pull/165).

### Changed

* Changed conversion logic in import rewrite (https://github.com/xkikeg/okane/pull/162).

### Fixed

* Print the line number on parse failure (https://github.com/xkikeg/okane/pull/153).
* Print the transaction on failed balance (https://github.com/xkikeg/okane/pull/155).


## [0.10.0] - 2024-07-05

### Added

* Added `balance` and `register` CLI command with limited functionality (https://github.com/xkikeg/okane/pull/147).
* Added `accounts` CLI command to list all accounts (https://github.com/xkikeg/okane/pull/128).
* Added `primitve flatten` CLI command to resolve include statement (https://github.com/xkikeg/okane/pull/127).

### Changed

* User can shorten command, such as reg instead of register (https://github.com/xkikeg/okane/pull/132).
* Zero-copy parser (https://github.com/xkikeg/okane/pull/134, https://github.com/xkikeg/okane/pull/136).
* Pretty printing error report (https://github.com/xkikeg/okane/pull/141).

### Fixed

* Fixed ClearState parse at posting (https://github.com/xkikeg/okane/pull/129).
* Fixed benchmark input (https://github.com/xkikeg/okane/pull/133).

## [0.9.0] - 2024-05-12

### Added

* Supported ISO Camt053 DAJT (Debit Adjustment) code (https://github.com/xkikeg/okane/pull/117).

### Changed

* Renamed `equivalent_amount` to `secondary_amount`, with `secondary_commodity` (https://github.com/xkikeg/okane/pull/111).

### Fixed

* Fixed the issue that amount is presented in a negative value by mistake (https://github.com/xkikeg/okane/pull/112).
* Fixed the `format` command to properly accept contiguous transactions (https://github.com/xkikeg/okane/pull/116).

## [0.8.0] - 2024-02-03

### Changed

* Renamed `equivalent_absolute` to `equivalent_amount` (https://github.com/xkikeg/okane/pull/109).

### Fixed

* Fixed import with commodity conversion spec (https://github.com/xkikeg/okane/pull/108).

## [0.7.0] - 2023-11-16

### Added

* Supported comma separated amount to be formatted (https://github.com/xkikeg/okane/pull/99).
* Supported commodity format sub-directive (https://github.com/xkikeg/okane/pull/102).
* Supported `Air-*:` annotations in viseca format (https://github.com/xkikeg/okane/pull/98).

### Changed

* Exposed more fields in `repl` structs (https://github.com/xkikeg/okane/pull/97).
* Unify `repl::Amount` into `repl::expr::Amount` (https://github.com/xkikeg/okane/pull/97).

## [0.6] - 2023-04-14

### Changed

* Factored out core library as an independent crate (https://github.com/xkikeg/okane/pull/90).

## [0.5.4] - 2023-03-03

### Added

* Added bunch of directives.
    - Added account, commodity directive (https://github.com/xkikeg/okane/issues/77).
    - Added include directive (https://github.com/xkikeg/okane/issues/74).
    - Added apply tag directive (https://github.com/xkikeg/okane/issues/71).
    - Added top level comment (https://github.com/xkikeg/okane/issues/68).

### Changed

* Made rewrite rule case insensitive, which is more practical (https://github.com/xkikeg/okane/issues/75).

### Fixed

* Allowed to use "yyyy-mm-dd" syntax date (https://github.com/xkikeg/okane/issues/80).
* Properly handle metadata / apply tag with typed value (https://github.com/xkikeg/okane/issues/81).

## [0.5.3] - 2022-12-15
### Added
* Added ja-JP README.

### Fixed
* Dependencies updated to the latest version.

## [0.5.2] - yyyy-mm-dd

### Added
* Properly handles lot information in the format command.
* Adds configuration to skip initial lines for importing CSV files.

### Fixed
* Adds `STDO` (standing order) subfamily codes in ISO Camt053.
