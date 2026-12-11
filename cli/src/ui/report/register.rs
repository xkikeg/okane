//! Register drill-down screen: its rows, the scope it is filtered to, and the
//! search over its entries.

use std::cmp::max;

use chrono::NaiveDate;
use crossterm::event::{KeyCode, KeyEvent};
use okane_core::report::query::{Conversion, DateRange};
use okane_core::report::{Account, AccountAggregate, Amount};
use regex::Regex;

use crate::ui::table::{NavCommand, TableNav, key_to_nav};

use super::balance::TOTAL_LABEL;
use super::render::amount_line_count;
use super::search::{
    SearchContext, SearchIntent, SearchKey, SearchMessage, SearchState, Searchable,
};

/// What a register drill-in from the balance screen should match.
#[derive(Debug, Clone, Copy)]
pub enum RegisterScope<'ctx> {
    /// Exactly one account (flat-view drill-in).
    Single(Account<'ctx>),
    /// An account and all of its descendants (tree-view drill-in).
    Subtree(AccountAggregate<'ctx>),
    /// Every account — the drill-in of the balance screen's total row, which
    /// stands for the whole ledger the same way a parent row stands for its
    /// subtree.
    All,
}

impl<'ctx> RegisterScope<'ctx> {
    /// The account/prefix name shown in the register title.
    pub fn display_name(&self) -> &'ctx str {
        match self {
            RegisterScope::Single(account) => account.as_str(),
            RegisterScope::Subtree(aggregate) => aggregate.as_str(),
            RegisterScope::All => TOTAL_LABEL,
        }
    }

    /// Owned form that survives a reload (see [`OwnedRegisterScope`]).
    pub(super) fn as_owned_scope(self) -> OwnedRegisterScope {
        match self {
            RegisterScope::Single(account) => {
                OwnedRegisterScope::Single(account.as_str().to_owned())
            }
            RegisterScope::Subtree(aggregate) => {
                OwnedRegisterScope::Subtree(aggregate.as_str().to_owned())
            }
            RegisterScope::All => OwnedRegisterScope::All,
        }
    }
}

/// Owned mirror of [`RegisterScope`] that survives a reload: the arena reset
/// invalidates the `'ctx` references, so the scope is kept by account name and
/// rebuilt with [`super::balance::BalanceView::resolve_scope`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnedRegisterScope {
    /// A single account, by full name.
    Single(String),
    /// An account and all its descendants, by full name.
    Subtree(String),
    /// Every account; nothing to re-resolve, so it always survives a reload.
    All,
}

impl OwnedRegisterScope {
    /// The account/prefix name the register was filtered to.
    pub(super) fn name(&self) -> &str {
        match self {
            OwnedRegisterScope::Single(name) | OwnedRegisterScope::Subtree(name) => name,
            OwnedRegisterScope::All => TOTAL_LABEL,
        }
    }
}

/// One row of the register table.
///
/// The account is implied by the active [`RegisterView`] (exact-match
/// filter), so it is not duplicated per row.
#[derive(Debug, Clone)]
pub struct RegisterRow<'ctx> {
    pub date: NaiveDate,
    pub payee: String,
    pub amount: Amount<'ctx>,
    pub total: Amount<'ctx>,
}

impl RegisterRow<'_> {
    /// Number of table rows this entry occupies (>= 1) — the taller of its two
    /// amount columns, since each contributes one line per commodity.
    pub fn line_count(&self) -> u16 {
        max(
            amount_line_count(&self.amount),
            amount_line_count(&self.total),
        )
    }
}

impl Searchable for RegisterRow<'_> {
    /// Register search matches the payee or the date as shown (`YYYY-MM-DD`),
    /// so `/2024-03` jumps to March. Fields are matched one at a time, so `^`
    /// and `$` anchor to either field rather than to a joined line.
    fn is_match(&self, re: &Regex) -> bool {
        re.is_match(&self.payee) || re.is_match(&self.date.to_string())
    }
}

/// Query parameters reused for every register lookup during the session
/// (built once from the CLI's `EvalOptions`).
#[derive(Debug, Clone, Copy)]
pub struct RegisterQueryTemplate<'ctx> {
    pub conversion: Option<Conversion<'ctx>>,
    pub date_range: DateRange,
}

/// State for the register drill-down screen.
#[derive(Debug)]
pub struct RegisterView<'ctx> {
    /// What this register is filtered to (single account or subtree). Also the
    /// source of the title-bar label (see [`Self::title`]).
    pub scope: RegisterScope<'ctx>,
    pub rows: Vec<RegisterRow<'ctx>>,
    pub nav: TableNav,
    /// Cached `(amount, total)` column widths. The amounts are fixed for the
    /// life of the view, so the renderer computes these once (scanning all
    /// rows) on first draw and reuses them, keeping per-frame work
    /// proportional to the viewport rather than the row count.
    pub col_widths: Option<(u16, u16)>,
    /// Payee / date search on this register and its history.
    pub search: SearchState,
}

impl<'ctx> RegisterView<'ctx> {
    pub fn new(scope: RegisterScope<'ctx>, rows: Vec<RegisterRow<'ctx>>) -> Self {
        let mut nav = TableNav::with_lines(rows.iter().map(RegisterRow::line_count));
        // Most recent entry is the most useful starting point — its *last* row,
        // so the running total it carries is on screen whole. Landing on its
        // first row would pin that row to the bottom edge and cut the rest of
        // the entry off below it.
        nav.select_last_row();
        Self {
            scope,
            rows,
            nav,
            col_widths: None,
            search: SearchState::default(),
        }
    }

    /// The account/prefix name shown in the title bar (always the scope's name).
    pub fn title(&self) -> &'ctx str {
        self.scope.display_name()
    }

    /// Applies a [`RegisterMessage`], returning a [`RegisterAction`] for the
    /// cross-screen transitions the view cannot perform itself.
    /// Search patterns are translated through `cx`, the session's.
    pub(super) fn update(
        &mut self,
        msg: RegisterMessage,
        cx: SearchContext<'_>,
    ) -> Option<RegisterAction> {
        match msg {
            RegisterMessage::Nav(cmd) => {
                self.search.end_interactive();
                self.nav.apply(cmd);
            }
            RegisterMessage::Search(msg) => self.search.update(msg, &mut self.nav, &self.rows, cx),
            RegisterMessage::EndSearch => self.search.end_interactive(),
            RegisterMessage::Leave => return Some(RegisterAction::Leave),
        }
        None
    }

    /// Matches the active search again, as after the session switched its
    /// syntax.
    pub(super) fn recompute_search(&mut self, cx: SearchContext<'_>) {
        self.search.recompute(&mut self.nav, &self.rows, cx);
    }

    /// Translates a key event into a [`RegisterMessage`]. The editing search
    /// phases own every key; otherwise navigation and leaving map as usual.
    /// Global keys (`Ctrl-C`, reload) are left for [`super::event`], so `None`
    /// lets them fall through.
    pub(super) fn key_to_message(&self, key: KeyEvent) -> Option<RegisterMessage> {
        match self.search.key_to_message(key) {
            SearchKey::Message(msg) => return Some(RegisterMessage::Search(msg)),
            SearchKey::Swallow => return None,
            SearchKey::Pass => {}
        }
        if let Some(cmd) = key_to_nav(key) {
            return Some(RegisterMessage::Nav(cmd));
        }
        match key.code {
            // RET leaves an interactive search, as it does on the balance
            // screen; here there is no register to open on top of that.
            KeyCode::Enter if self.search.is_interactive() => Some(RegisterMessage::EndSearch),
            KeyCode::Char('q') | KeyCode::Esc => Some(RegisterMessage::Leave),
            _ => None,
        }
    }
}

/// Messages handled by the register drill-down screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterMessage {
    /// Move the selection within the register table.
    Nav(NavCommand),
    /// A message for the payee / date search.
    Search(SearchMessage),
    /// End an interactive search, keeping the selection (RET).
    EndSearch,
    /// Leave the register and return to the balance screen.
    Leave,
}

/// Effect a [`RegisterView`] asks the [`App`](super::app::App) to perform;
/// everything else is handled inside the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterAction {
    /// Return to the balance screen.
    Leave,
}

/// Snapshot of register view that survives a reload, as part of
/// [`super::app::UiSnapshot`].
#[derive(Debug, Clone)]
pub struct RegisterSnapshot {
    /// What the register was filtered to (single account or subtree), owned so
    /// it survives the arena reset.
    pub(super) scope: OwnedRegisterScope,
    /// Index of the selected entry — an index into
    /// [`RegisterView::rows`], not a table row, so it survives an entry
    /// whose line count changes with the data.
    pub(super) cursor: usize,
    /// Active search intent; the matches are recomputed on restore.
    pub(super) search: Option<SearchIntent>,
}

impl RegisterSnapshot {
    /// Captures a register view's scope (owned) and cursor.
    pub(super) fn capture(view: &RegisterView<'_>) -> Self {
        Self {
            scope: view.scope.as_owned_scope(),
            cursor: view.nav.selected_item().unwrap_or(0),
            search: view.search.intent(),
        }
    }

    pub(super) fn scope(&self) -> &OwnedRegisterScope {
        &self.scope
    }

    pub(super) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(super) fn search(&self) -> Option<&SearchIntent> {
        self.search.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::super::search::{SearchSyntax, Translator};
    use super::*;

    use bumpalo::Bump;
    use crossterm::event::KeyModifiers;

    use super::super::search::SearchDirection;
    use super::super::testing::make_account;

    /// Plain-regex search, as without migemo.
    const PLAIN: SearchContext<'static> = SearchContext {
        translator: Translator::PLAIN,
        syntax: SearchSyntax::Regex,
    };

    /// A register view for `account` with `n` one-line rows, cursor on the last.
    fn register_view<'ctx>(account: Account<'ctx>, n: usize) -> RegisterView<'ctx> {
        let rows: Vec<RegisterRow<'ctx>> = (0..n)
            .map(|i| RegisterRow {
                date: NaiveDate::from_ymd_opt(2024, 1, (i + 1) as u32).unwrap(),
                payee: "payee".to_owned(),
                amount: Amount::zero(),
                total: Amount::zero(),
            })
            .collect();
        RegisterView::new(RegisterScope::Single(account), rows)
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl_key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    #[test]
    fn new_selects_last_entry() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let view = register_view(account, 3);
        assert_eq!(view.nav.selected_item(), Some(2));
    }

    #[test]
    fn nav_moves_and_clamps_selection() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = register_view(account, 3);
        view.update(RegisterMessage::Nav(NavCommand::First), PLAIN);
        assert_eq!(view.nav.selected_row(), 0);
        assert_eq!(
            view.update(RegisterMessage::Nav(NavCommand::Up), PLAIN),
            None
        );
        assert_eq!(view.nav.selected_row(), 0);
        view.update(RegisterMessage::Nav(NavCommand::Down), PLAIN);
        assert_eq!(view.nav.selected_row(), 1);
        view.update(RegisterMessage::Nav(NavCommand::Last), PLAIN);
        assert_eq!(view.nav.selected_row(), 2);
    }

    #[test]
    fn leave_returns_action() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = register_view(account, 1);
        assert_eq!(
            view.update(RegisterMessage::Leave, PLAIN),
            Some(RegisterAction::Leave)
        );
    }

    #[test]
    fn key_to_message_maps_nav_and_leave() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let view = register_view(account, 1);
        assert_eq!(
            view.key_to_message(key(KeyCode::Down)),
            Some(RegisterMessage::Nav(NavCommand::Down))
        );
        assert_eq!(
            view.key_to_message(key(KeyCode::Char('k'))),
            Some(RegisterMessage::Nav(NavCommand::Up))
        );
        assert_eq!(
            view.key_to_message(ctrl_key('n')),
            Some(RegisterMessage::Nav(NavCommand::Down))
        );
        assert_eq!(
            view.key_to_message(key(KeyCode::Char('q'))),
            Some(RegisterMessage::Leave)
        );
        assert_eq!(
            view.key_to_message(key(KeyCode::Esc)),
            Some(RegisterMessage::Leave)
        );
    }

    /// While the pattern is being typed, keys the search has no use for are
    /// eaten rather than reaching navigation.
    #[test]
    fn incremental_search_swallows_navigation_keys() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        assert_eq!(view.key_to_message(key(KeyCode::Down)), None);
        assert_eq!(view.key_to_message(key(KeyCode::PageDown)), None);
    }

    #[test]
    fn key_to_message_leaves_global_keys_unmapped() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let view = register_view(account, 1);
        // Enter and reload keys fall through to the event layer.
        assert_eq!(view.key_to_message(key(KeyCode::Enter)), None);
        assert_eq!(view.key_to_message(key(KeyCode::Char('r'))), None);
        assert_eq!(view.key_to_message(key(KeyCode::F(5))), None);
    }

    /// A register view over `(date, payee)` entries, cursor on the last.
    fn view_of<'ctx>(account: Account<'ctx>, entries: &[(&str, &str)]) -> RegisterView<'ctx> {
        let rows = entries
            .iter()
            .map(|(date, payee)| RegisterRow {
                date: date.parse().unwrap(),
                payee: (*payee).to_owned(),
                amount: Amount::zero(),
                total: Amount::zero(),
            })
            .collect();
        RegisterView::new(RegisterScope::Single(account), rows)
    }

    const ENTRIES: &[(&str, &str)] = &[
        ("2024-01-05", "Grocery store"),
        ("2024-02-10", "Salary"),
        ("2024-03-01", "Grocery store"),
        ("2024-03-15", "Rent"),
    ];

    /// Types `pattern` into the open search.
    fn type_in(view: &mut RegisterView<'_>, pattern: &str) {
        for c in pattern.chars() {
            view.update(RegisterMessage::Search(SearchMessage::Push(c)), PLAIN);
        }
    }

    fn matched(view: &RegisterView<'_>) -> Vec<usize> {
        view.search.active.as_ref().unwrap().matched_rows().to_vec()
    }

    #[test]
    fn search_matches_payee_case_insensitively() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        type_in(&mut view, "grocery");
        assert_eq!(matched(&view), [0, 2]);
        // Modal search jumps forward from the origin (the last entry), wrapping.
        assert_eq!(view.nav.selected_item(), Some(0));
    }

    #[test]
    fn search_matches_date() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        type_in(&mut view, "2024-03");
        assert_eq!(matched(&view), [2, 3]);
        // `^` anchors to each field on its own.
        view.update(RegisterMessage::Search(SearchMessage::Cancel), PLAIN);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        type_in(&mut view, "^s");
        assert_eq!(matched(&view), [1]);
    }

    #[test]
    fn fixed_search_steps_and_esc_closes_before_leaving() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        type_in(&mut view, "grocery");
        view.update(RegisterMessage::Search(SearchMessage::Submit), PLAIN);
        assert_eq!(
            view.key_to_message(key(KeyCode::Char('n'))),
            Some(RegisterMessage::Search(SearchMessage::Next))
        );
        view.update(RegisterMessage::Search(SearchMessage::Next), PLAIN);
        assert_eq!(view.nav.selected_item(), Some(2));
        // Esc ends the search first; only the next Esc leaves the register.
        assert_eq!(
            view.key_to_message(key(KeyCode::Esc)),
            Some(RegisterMessage::Search(SearchMessage::Close))
        );
        view.update(RegisterMessage::Search(SearchMessage::Close), PLAIN);
        assert_eq!(
            view.key_to_message(key(KeyCode::Esc)),
            Some(RegisterMessage::Leave)
        );
        assert_eq!(&view.search.last, "grocery");
    }

    #[test]
    fn incremental_search_takes_letters_as_text() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        for c in ['q', 'j', 'r'] {
            assert_eq!(
                view.key_to_message(key(KeyCode::Char(c))),
                Some(RegisterMessage::Search(SearchMessage::Push(c)))
            );
        }
    }

    #[test]
    fn isearch_enter_ends_search_keeping_selection() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(
            RegisterMessage::Search(SearchMessage::StartInteractive(SearchDirection::Backward)),
            PLAIN,
        );
        type_in(&mut view, "salary");
        assert_eq!(view.nav.selected_item(), Some(1));
        assert_eq!(
            view.key_to_message(key(KeyCode::Enter)),
            Some(RegisterMessage::EndSearch)
        );
        view.update(RegisterMessage::EndSearch, PLAIN);
        assert!(view.search.active.is_none());
        assert_eq!(view.nav.selected_item(), Some(1));
        assert_eq!(&view.search.last, "salary");
    }

    #[test]
    fn snapshot_carries_the_active_search() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut view = view_of(account, ENTRIES);
        view.update(RegisterMessage::Search(SearchMessage::StartModal), PLAIN);
        type_in(&mut view, "rent");
        let snapshot = RegisterSnapshot::capture(&view);
        assert_eq!(snapshot.search().map(|i| i.input.as_str()), Some("rent"));
    }
}
