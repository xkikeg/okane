//! UI application state.
//!
//! Follows The Elm Architecture: state lives in [`App`], all transitions go
//! through [`App::update`] driven by a [`Message`]. Key handling in
//! [`super::event`] translates raw `KeyEvent`s into messages based on the
//! currently active screen and overlay.
//!
//! [`App`] is a thin dispatcher over two screen states: the persistent
//! [`BalanceView`] (the account list/tree, always present) and the transient
//! [`RegisterView`] nested in [`Screen::Register`]. Balance-screen transitions
//! are delegated to [`BalanceView`]; [`App`] owns only the cross-screen
//! concerns — the focused screen, the modal overlay, the footer notice, and
//! the reload snapshot.

use std::cmp::min;

use okane_core::report::BalanceTreeNode;

use super::balance::{BalanceAction, BalanceMessage, BalanceSnapshot, BalanceView};
use super::form::{FormAction, FormMessage, OptionsForm};
use super::help;
use super::options::{QueryOptions, QueryState};
use super::overlay::{Overlay, ScrollDelta};
use super::register::{
    RegisterAction, RegisterMessage, RegisterRow, RegisterScope, RegisterSnapshot, RegisterView,
};
use super::search::{SearchContext, SearchState, SearchSyntax, Translator};

/// Top-level screen the user is currently looking at.
#[derive(Debug)]
pub enum Screen<'ctx> {
    Balance,
    /// Boxed: the register view is far larger than the empty balance variant.
    Register(Box<RegisterView<'ctx>>),
}

/// Messages that drive state transitions (Elm-style).
///
/// [`App`] owns only the cross-screen messages; per-screen behavior is carried
/// by [`BalanceMessage`] and [`RegisterMessage`] and routed to the focused
/// component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// A message routed to the balance screen.
    Balance(BalanceMessage),
    /// A message routed to the active register screen.
    Register(RegisterMessage),
    /// A message routed to the open query-options form.
    Form(FormMessage),
    /// User asked to quit from balance — show the confirmation overlay.
    RequestQuit,
    /// Confirm quit from the overlay.
    ConfirmQuit,
    /// Dismiss the current overlay.
    DismissOverlay,
    /// Show the key help for the focused screen (`?` / `F1`).
    ShowHelp,
    /// Open the query-options form (`.`).
    ShowOptions,
    /// Scroll the body of a scrollable overlay.
    OverlayScroll(ScrollDelta),
    /// Unconditional quit (Ctrl-C).
    QuitImmediate,
    /// Re-read the ledger data from disk (`r` / `F5`), keeping the UI state.
    Reload,
    /// Switch the session's search syntax between migemo and regex (`M-m`),
    /// and match the focused screen's search again in the new one.
    ToggleSearchSyntax,
}

/// Effect requested by [`App::update`] that requires resources the pure
/// state machine does not own (here: `&mut Ledger` to compute a register or a
/// balance). Fulfilled by [`super::fulfill`].
#[derive(Debug, Clone)]
pub enum Command<'ctx> {
    LoadRegister {
        scope: RegisterScope<'ctx>,
    },
    /// Re-run the whole load/process pipeline and swap the data in.
    Reload,
    /// Re-run the report under the options just applied in the `.` form.
    ApplyOptions(QueryOptions),
}

/// UI state that survives a reload, captured by [`App::snapshot`] and
/// re-applied by [`App::restore`]. Everything is plain owned data — arena
/// references would dangle across the reload's arena reset, so accounts
/// are kept by name and re-resolved against the rebuilt session.
#[derive(Debug, Clone)]
pub struct UiSnapshot {
    /// Balance-screen state (selection, search, mode, fold state).
    balance: BalanceSnapshot,
    /// Snapshot of the register if it's the register screen.
    /// Extend this once [`Screen`] is more than 2 states.
    register: Option<RegisterSnapshot>,
    /// The register screen's search history (see [`App::register_last_search`]).
    register_last_search: String,
    /// The session's search syntax (see [`App::search_syntax`]).
    search_syntax: SearchSyntax,
}

impl UiSnapshot {
    /// The search syntax the session had.
    pub fn search_syntax(&self) -> SearchSyntax {
        self.search_syntax
    }
}

/// Application state for the TUI session.
#[derive(Debug)]
pub struct App<'ctx> {
    pub source_display: String,
    /// Balance screen state — always present; the register screen is a
    /// transient drill-in drawn over it.
    pub balance: BalanceView<'ctx>,
    pub screen: Screen<'ctx>,
    pub overlay: Option<Overlay>,
    /// Transient one-line notice shown in the footer. Cleared on the next key
    /// press. Failures worth reading in full go to [`Overlay::Error`] instead,
    /// which is dismissed explicitly.
    pub error_toast: Option<String>,
    /// The query the shown report was computed with: the options as stated, and
    /// the resolved parameters every register lookup reuses. Replaced whole
    /// whenever the report is recomputed, so the two never drift.
    pub query: QueryState<'ctx>,
    /// The register screen's search history, kept here while no register is
    /// open: a register view lives only as long as one drill-in, but its
    /// history is the register screen's, separate from the balance one.
    pub register_last_search: String,
    /// How both screens' searches turn a typed pattern into a regex (plain, or
    /// migemo). Borrowed from the session config, which owns the migemo
    /// dictionary and outlives every app a reload builds.
    pub translator: &'ctx Translator,
    /// What both screens' search patterns are read as. The session's rather
    /// than a screen's, so `M-m` on one screen holds on the other, and kept
    /// across reloads by [`UiSnapshot`]. Always [`SearchSyntax::Regex`]
    /// without migemo.
    pub search_syntax: SearchSyntax,
    pub should_quit: bool,
}

impl<'ctx> App<'ctx> {
    /// Builds an app from a [`BalanceTree`](okane_core::report::BalanceTree)'s
    /// nodes, starting in flat mode with the derived rows. An empty `tree`
    /// yields an app with no rows (used for the empty/error session).
    pub fn new(
        source_display: String,
        tree: Vec<BalanceTreeNode<'ctx>>,
        query: QueryState<'ctx>,
    ) -> Self {
        Self {
            source_display,
            balance: BalanceView::new(tree),
            screen: Screen::Balance,
            overlay: None,
            error_toast: None,
            query,
            register_last_search: String::new(),
            translator: Translator::PLAIN,
            search_syntax: SearchSyntax::Regex,
            should_quit: false,
        }
    }

    /// Searches both screens through `translator`, the translation the
    /// session was configured with (plain regex, or migemo), reading patterns
    /// in `syntax` until `M-m` switches it.
    pub fn with_search(mut self, translator: &'ctx Translator, syntax: SearchSyntax) -> Self {
        self.search_syntax = if translator.has_migemo() {
            syntax
        } else {
            SearchSyntax::Regex
        };
        self.translator = translator;
        self
    }

    /// What the screens' searches translate their patterns through.
    pub fn search_context(&self) -> SearchContext<'ctx> {
        SearchContext {
            translator: self.translator,
            syntax: self.search_syntax,
        }
    }

    /// Whether the focused screen has a search up, which `M-m` acts on.
    pub fn is_searching(&self) -> bool {
        match &self.screen {
            Screen::Balance => self.balance.search.active.is_some(),
            Screen::Register(view) => view.search.active.is_some(),
        }
    }

    /// The syntax to show in the search bar, or `None` without migemo, where
    /// there is no choice to show.
    pub fn shown_search_syntax(&self) -> Option<SearchSyntax> {
        self.translator.has_migemo().then_some(self.search_syntax)
    }

    /// Builds an app from pre-derived balance rows, with no backing tree.
    /// Test-only helper for driving the pure state machine; production always
    /// goes through [`Self::new`] with a real tree.
    #[cfg(test)]
    pub fn with_rows(
        source_display: String,
        balance_rows: Vec<super::balance::BalanceRow<'ctx>>,
        query: QueryState<'ctx>,
    ) -> Self {
        Self {
            source_display,
            balance: BalanceView::with_rows(balance_rows),
            screen: Screen::Balance,
            overlay: None,
            error_toast: None,
            query,
            register_last_search: String::new(),
            translator: Translator::PLAIN,
            search_syntax: SearchSyntax::Regex,
            should_quit: false,
        }
    }

    /// Applies a message; optionally returns a [`Command`] for the event
    /// loop to execute (the only impure step in this flow).
    pub fn update(&mut self, msg: Message) -> Option<Command<'ctx>> {
        // Any key press dismisses a transient error notice.
        self.error_toast = None;

        // QuitImmediate is honored regardless of overlay/screen.
        if matches!(msg, Message::QuitImmediate) {
            self.should_quit = true;
            return None;
        }

        if self.overlay.is_some() {
            match msg {
                // The form is the one overlay that is interacted with rather
                // than read, so it takes its messages while it is up.
                Message::Form(form_msg) => return self.update_form(form_msg),
                Message::ConfirmQuit => self.should_quit = true,
                Message::DismissOverlay => self.overlay = None,
                Message::OverlayScroll(delta) => {
                    if let Some(popup) = self.overlay.as_mut().and_then(Overlay::scrollable_mut) {
                        popup.scroll(delta);
                    }
                }
                // Quitting from the error modal skips the dismiss step: fall
                // through so the quit prompt replaces it.
                Message::RequestQuit if matches!(self.overlay, Some(Overlay::Error(_))) => {
                    self.overlay = Some(Overlay::QuitConfirm);
                }
                // Retrying from the error modal: the reload rebuilds the whole
                // session (and this overlay with it).
                Message::Reload if matches!(self.overlay, Some(Overlay::Error(_))) => {
                    return Some(Command::Reload);
                }
                // Ignore other input while a modal is up.
                _ => {}
            }
            return None;
        }

        match msg {
            // Route to the focused component; translate its action into the
            // cross-screen effect App owns.
            Message::Balance(balance_msg) => {
                if matches!(self.screen, Screen::Balance)
                    && let Some(action) = self.balance.update(balance_msg, self.search_context())
                {
                    return Some(match action {
                        BalanceAction::OpenRegister { scope } => Command::LoadRegister { scope },
                    });
                }
            }
            Message::Register(register_msg) => {
                let cx = self.search_context();
                if let Screen::Register(view) = &mut self.screen
                    && let Some(action) = view.update(register_msg, cx)
                {
                    match action {
                        RegisterAction::Leave => {
                            self.register_last_search = std::mem::take(&mut view.search.last);
                            self.screen = Screen::Balance;
                        }
                    }
                }
            }
            Message::RequestQuit => {
                if matches!(self.screen, Screen::Balance) {
                    self.overlay = Some(Overlay::QuitConfirm);
                }
            }
            Message::Reload => return Some(Command::Reload),
            Message::ToggleSearchSyntax => {
                if self.translator.has_migemo() {
                    self.search_syntax = self.search_syntax.toggled();
                    let cx = self.search_context();
                    match &mut self.screen {
                        Screen::Balance => self.balance.recompute_search(cx),
                        Screen::Register(view) => view.recompute_search(cx),
                    }
                }
            }
            Message::ShowHelp => self.overlay = Some(Overlay::Help(help::popup(&self.screen))),
            Message::ShowOptions => {
                self.overlay = Some(Overlay::Options(OptionsForm::new(&self.query.options)));
            }
            // Already handled above, or only meaningful while an overlay is up.
            Message::QuitImmediate
            | Message::ConfirmQuit
            | Message::DismissOverlay
            | Message::Form(_)
            | Message::OverlayScroll(_) => {}
        }
        None
    }

    /// Routes a message to the open query-options form and acts on what it
    /// asks for. Applying closes the form and hands the new options to the
    /// event loop, which is where the ledger they are queried against lives.
    fn update_form(&mut self, msg: FormMessage) -> Option<Command<'ctx>> {
        let Some(Overlay::Options(form)) = self.overlay.as_mut() else {
            return None;
        };
        match form.update(msg)? {
            FormAction::Cancel => self.overlay = None,
            FormAction::Apply(options) => {
                self.overlay = None;
                return Some(Command::ApplyOptions(options));
            }
        }
        None
    }

    /// Called by the event loop once a [`Command::LoadRegister`] has been
    /// fulfilled.
    pub fn show_register(&mut self, scope: RegisterScope<'ctx>, rows: Vec<RegisterRow<'ctx>>) {
        let mut view = RegisterView::new(scope, rows);
        view.search = SearchState::new(std::mem::take(&mut self.register_last_search));
        self.screen = Screen::Register(Box::new(view));
    }

    /// Like [`Self::show_register`], but restores a previous cursor position
    /// (an entry index, clamped to the new entry count) and search instead of
    /// jumping to the last entry. Used when re-entering the register after a
    /// reload.
    pub fn show_register_at(
        &mut self,
        scope: RegisterScope<'ctx>,
        rows: Vec<RegisterRow<'ctx>>,
        snapshot: &RegisterSnapshot,
    ) {
        let mut view = RegisterView::new(scope, rows);
        if let Some(last) = view.nav.item_count().checked_sub(1) {
            view.nav.select_item(min(snapshot.cursor(), last));
        }
        let history = std::mem::take(&mut self.register_last_search);
        view.search.restore(
            snapshot.search(),
            &history,
            &view.rows,
            self.search_context(),
        );
        self.screen = Screen::Register(Box::new(view));
    }

    /// Captures the UI state that should survive a reload as owned data
    /// (no `'ctx` borrows): the whole session, arena included, is torn
    /// down before the snapshot is restored into the next one.
    pub fn snapshot(&self) -> UiSnapshot {
        UiSnapshot {
            balance: self.balance.snapshot(),
            register: match &self.screen {
                Screen::Balance => None,
                Screen::Register(view) => Some(RegisterSnapshot::capture(view)),
            },
            register_last_search: match &self.screen {
                Screen::Balance => self.register_last_search.clone(),
                Screen::Register(view) => view.search.last.clone(),
            },
            search_syntax: self.search_syntax,
        }
    }

    /// Restores a [`UiSnapshot`] into this freshly-built `App`: the balance
    /// screen is restored first (mode, fold state, selection, and search are
    /// reapplied against the new rows).
    ///
    /// When the snapshot had the register screen open, returns
    /// `Some((scope, register_snapshot))` asking the caller to re-query that
    /// register and open it via [`Self::show_register_at`]. If the account no
    /// longer exists, stays on the balance screen (with a notice) and returns
    /// `None`.
    pub fn restore<'s>(
        &mut self,
        snapshot: &'s UiSnapshot,
    ) -> Option<(RegisterScope<'ctx>, &'s RegisterSnapshot)> {
        if self.translator.has_migemo() {
            self.search_syntax = snapshot.search_syntax;
        }
        self.balance
            .restore(&snapshot.balance, self.search_context());
        self.register_last_search = snapshot.register_last_search.clone();

        let register = snapshot.register.as_ref()?;
        match self.balance.resolve_scope(register.scope()) {
            Some(register_scope) => Some((register_scope, register)),
            None => {
                let name = register.scope().name();
                self.error_toast = Some(format!(
                    "account {name} is gone after reload; back to balance"
                ));
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use assert_matches::assert_matches;
    use bumpalo::Bump;
    use chrono::NaiveDate;
    use okane_core::report::{Account, Amount, ReportContext};

    use crate::ui::table::{NavCommand, TableNav};

    use super::super::balance::BalanceRow;
    use super::super::overlay::TextPopup;
    use super::super::register::OwnedRegisterScope;
    use super::super::search::SearchMessage;
    use super::super::testing::{make_account, process, query_state};

    /// Build an `App` with no balance rows — sufficient for testing the
    /// pure state machine. (Constructing a `BalanceRow` requires an
    /// `Account<'ctx>`, whose interner has no public constructor outside
    /// `okane_core`, so we side-step it.)
    fn app_no_rows<'ctx>() -> App<'ctx> {
        App::new("test".to_owned(), Vec::new(), query_state())
    }

    /// Process a ledger containing `names` and return the context plus an
    /// `App` whose balance rows are those accounts, in order, with zero
    /// amounts. Row index `i` corresponds to `names[i]`.
    fn make_balance_app<'ctx>(
        arena: &'ctx Bump,
        names: &[&str],
    ) -> (ReportContext<'ctx>, App<'ctx>) {
        let mut content = String::from("2024/01/01 Init\n");
        for name in names {
            content.push_str(&format!("    {name}    1 USD\n"));
        }
        content.push_str("    Equity\n");
        let (ctx, _ledger) = process(arena, &content);
        let rows: Vec<BalanceRow> = names
            .iter()
            .map(|n| BalanceRow::flat(ctx.account(n).unwrap(), Amount::zero()))
            .collect();
        let app = App::with_rows("test".to_owned(), rows, query_state());
        (ctx, app)
    }

    const ACCOUNTS: &[&str] = &[
        "Assets:Bank",      // 0
        "Assets:Cash",      // 1
        "Expenses:Food",    // 2
        "Income:Salary",    // 3
        "Liabilities:Card", // 4
    ];

    /// The selected *account* (an index into `app.balance.rows`), which is
    /// what every test below means — the table itself has one row per
    /// commodity line.
    fn selected(app: &App<'_>) -> Option<usize> {
        app.balance.nav.selected_item()
    }

    #[test]
    fn request_quit_on_balance_opens_overlay() {
        let mut app = app_no_rows();
        assert!(app.update(Message::RequestQuit).is_none());
        assert_eq!(app.overlay, Some(Overlay::QuitConfirm));
        assert!(!app.should_quit);
    }

    #[test]
    fn dismiss_overlay_keeps_session_alive() {
        let mut app = app_no_rows();
        app.update(Message::RequestQuit);
        app.update(Message::DismissOverlay);
        assert_eq!(app.overlay, None);
        assert!(!app.should_quit);
    }

    #[test]
    fn confirm_quit_from_overlay_quits() {
        let mut app = app_no_rows();
        app.update(Message::RequestQuit);
        app.update(Message::ConfirmQuit);
        assert!(app.should_quit);
    }

    #[test]
    fn quit_immediate_quits_from_any_state() {
        let mut app = app_no_rows();
        app.update(Message::RequestQuit);
        assert_eq!(app.overlay, Some(Overlay::QuitConfirm));
        app.update(Message::QuitImmediate);
        assert!(app.should_quit);
    }

    #[test]
    fn open_register_with_no_selection_is_noop() {
        let mut app = app_no_rows();
        assert!(
            app.update(Message::Balance(BalanceMessage::OpenRegister))
                .is_none()
        );
        assert!(matches!(app.screen, Screen::Balance));
    }

    #[test]
    fn nav_messages_ignored_while_overlay_visible() {
        let mut app = app_no_rows();
        // Pretend there are rows to move through by poking the nav directly.
        app.balance.nav = TableNav::new(3);
        app.update(Message::RequestQuit);
        app.update(Message::Balance(BalanceMessage::Nav(NavCommand::Down)));
        assert_eq!(app.balance.nav.selected_row(), 0);
    }

    fn popup(lines: usize, viewport_height: u16) -> TextPopup {
        let mut popup = TextPopup::new(
            "failed to load test.ledger".to_owned(),
            (0..lines).map(|i| format!("line {i}")).collect(),
        );
        popup.viewport_height = viewport_height;
        popup
    }

    fn app_with_error_modal<'ctx>() -> App<'ctx> {
        let mut app = app_no_rows();
        app.overlay = Some(Overlay::Error(popup(10, 4)));
        app
    }

    #[test]
    fn error_modal_scrolls_on_overlay_scroll() {
        let mut app = app_with_error_modal();
        assert!(
            app.update(Message::OverlayScroll(ScrollDelta::Bottom))
                .is_none()
        );
        assert_matches!(&app.overlay, Some(Overlay::Error(p)) if p.scroll == 6);
    }

    #[test]
    fn error_modal_survives_key_that_clears_footer_notice() {
        let mut app = app_with_error_modal();
        app.error_toast = Some("transient".to_owned());
        app.update(Message::Balance(BalanceMessage::Nav(NavCommand::Down)));
        assert!(app.error_toast.is_none());
        assert_matches!(app.overlay, Some(Overlay::Error(_)));
    }

    #[test]
    fn request_quit_replaces_error_modal_with_quit_prompt() {
        let mut app = app_with_error_modal();
        app.update(Message::RequestQuit);
        assert_eq!(app.overlay, Some(Overlay::QuitConfirm));
        assert!(!app.should_quit);
    }

    /// The help is built for the screen it was opened from, so the register's
    /// lists the register's keys.
    #[test]
    fn show_help_opens_the_help_of_the_focused_screen() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let mut app = app_no_rows();

        app.update(Message::ShowHelp);
        assert_matches!(&app.overlay, Some(Overlay::Help(p)) if p.title.contains("balance"));

        app.update(Message::DismissOverlay);
        app.screen = register_screen(account, TableNav::new(0));
        app.update(Message::ShowHelp);
        assert_matches!(&app.overlay, Some(Overlay::Help(p)) if p.title.contains("register"));
    }

    #[test]
    fn help_scrolls_on_overlay_scroll() {
        let mut app = app_no_rows();
        app.update(Message::ShowHelp);
        let popup = assert_matches!(app.overlay.as_mut(), Some(Overlay::Help(popup)) => popup);
        popup.viewport_height = 4;
        app.update(Message::OverlayScroll(ScrollDelta::Bottom));
        assert_matches!(&app.overlay, Some(Overlay::Help(p)) if p.scroll > 0);
    }

    /// The help is a read-and-leave page: while it is up, the keys underneath
    /// it do nothing.
    #[test]
    fn help_swallows_the_screen_underneath() {
        let mut app = app_no_rows();
        app.balance.nav = TableNav::new(3);
        app.update(Message::ShowHelp);
        app.update(Message::Balance(BalanceMessage::Nav(NavCommand::Down)));
        assert_eq!(app.balance.nav.selected_row(), 0);
        assert_matches!(app.overlay, Some(Overlay::Help(_)));
    }

    #[test]
    fn dismiss_closes_error_modal() {
        let mut app = app_with_error_modal();
        app.update(Message::DismissOverlay);
        assert_eq!(app.overlay, None);
    }

    /// The form opens on the query the report was computed with, so what it
    /// shows is what is in effect rather than a blank slate.
    #[test]
    fn show_options_opens_the_form_on_the_current_query() {
        let mut app = app_no_rows();
        app.query.options.exchange = Some("CHF".to_owned());
        app.update(Message::ShowOptions);
        assert_matches!(&app.overlay, Some(Overlay::Options(form)) => {
            assert_eq!(form.fields()[0].text(), "CHF");
        });
    }

    /// Applying closes the form and hands the options to the event loop, which
    /// is the only place that can run them against the ledger.
    #[test]
    fn applying_the_form_closes_it_and_asks_for_the_query() {
        let mut app = app_no_rows();
        app.update(Message::ShowOptions);
        for c in "CHF".chars() {
            app.update(Message::Form(FormMessage::Push(c)));
        }
        assert_matches!(
            app.update(Message::Form(FormMessage::Submit)),
            Some(Command::ApplyOptions(options)) => {
                assert_eq!(options.exchange.as_deref(), Some("CHF"));
            }
        );
        assert_eq!(app.overlay, None);
        // Nothing is in effect until the command has been fulfilled.
        assert_eq!(app.query.options.exchange, None);
    }

    #[test]
    fn cancelling_the_form_closes_it_without_a_command() {
        let mut app = app_no_rows();
        app.update(Message::ShowOptions);
        app.update(Message::Form(FormMessage::Push('X')));
        assert!(app.update(Message::Form(FormMessage::Cancel)).is_none());
        assert_eq!(app.overlay, None);
        assert_eq!(app.query.options.exchange, None);
    }

    /// A refused submit leaves the form up with the reason, and asks for
    /// nothing.
    #[test]
    fn a_form_that_does_not_parse_stays_open() {
        let mut app = app_no_rows();
        app.update(Message::ShowOptions);
        app.update(Message::Form(FormMessage::FocusNext)); // --historical
        app.update(Message::Form(FormMessage::FocusNext)); // --start
        for c in "yesterday".chars() {
            app.update(Message::Form(FormMessage::Push(c)));
        }
        assert!(app.update(Message::Form(FormMessage::Submit)).is_none());
        assert_matches!(&app.overlay, Some(Overlay::Options(form)) => {
            assert!(form.error().is_some());
        });
    }

    /// Like the help, the form takes the screen's keys away while it is up —
    /// it has to, since they are text in it.
    #[test]
    fn form_swallows_the_screen_underneath() {
        let mut app = app_no_rows();
        app.balance.nav = TableNav::new(3);
        app.update(Message::ShowOptions);
        app.update(Message::Balance(BalanceMessage::Nav(NavCommand::Down)));
        assert_eq!(app.balance.nav.selected_row(), 0);
        assert_matches!(app.overlay, Some(Overlay::Options(_)));
    }

    #[test]
    fn reload_through_error_modal_returns_command() {
        let mut app = app_with_error_modal();
        assert_matches!(app.update(Message::Reload), Some(Command::Reload));
    }

    #[test]
    fn reload_during_quit_prompt_is_ignored() {
        let mut app = app_no_rows();
        app.update(Message::RequestQuit);
        assert!(app.update(Message::Reload).is_none());
        assert_eq!(app.overlay, Some(Overlay::QuitConfirm));
    }

    /// A single-account register screen for `account` with `nav`.
    fn register_screen<'ctx>(account: Account<'ctx>, nav: TableNav) -> Screen<'ctx> {
        Screen::Register(Box::new(RegisterView {
            scope: RegisterScope::Single(account),
            rows: Vec::new(),
            nav,
            col_widths: None,
            search: SearchState::default(),
        }))
    }

    #[test]
    fn leave_register_returns_to_balance() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let mut app = app_no_rows();
        // Bypass show_register's RegisterView::new — it just needs *some*
        // register screen state to flip the enum variant.
        app.screen = register_screen(account, TableNav::new(0));
        app.update(Message::Register(RegisterMessage::Leave));
        assert!(matches!(app.screen, Screen::Balance));
    }

    /// Balance rows for `names` (must be sorted, matching `Balance::into_vec`
    /// order) resolved against an existing context.
    fn rows_of<'ctx>(ctx: &ReportContext<'ctx>, names: &[&str]) -> Vec<BalanceRow<'ctx>> {
        names
            .iter()
            .map(|n| BalanceRow::flat(ctx.account(n).unwrap(), Amount::zero()))
            .collect()
    }

    #[test]
    fn reload_message_produces_command() {
        let mut app = app_no_rows();
        assert_matches!(app.update(Message::Reload), Some(Command::Reload));
    }

    #[test]
    fn any_key_clears_error_notice() {
        let mut app = app_no_rows();
        app.error_toast = Some("boom".to_owned());
        app.update(Message::Balance(BalanceMessage::Nav(NavCommand::Down)));
        assert_eq!(app.error_toast, None);
    }

    /// A fresh `App` over `names`, as if built for the next session.
    fn next_app<'ctx>(ctx: &ReportContext<'ctx>, names: &[&str]) -> App<'ctx> {
        App::with_rows("test".to_owned(), rows_of(ctx, names), query_state())
    }

    #[test]
    fn restore_follows_selected_account() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        app.balance.nav.select_item(2); // Expenses:Food
        let snapshot = app.snapshot();

        let mut app = next_app(
            &ctx,
            &[
                "Assets:Cash",
                "Expenses:Food",
                "Income:Salary",
                "Liabilities:Card",
            ],
        );
        assert_matches!(app.restore(&snapshot), None);
        // Expenses:Food moved from index 2 to 1.
        assert_eq!(selected(&app), Some(1));
    }

    #[test]
    fn restore_vanished_account_selects_closest() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        app.balance.nav.select_item(2); // Expenses:Food
        let snapshot = app.snapshot();

        let mut app = next_app(
            &ctx,
            &[
                "Assets:Bank",
                "Assets:Cash",
                "Income:Salary",
                "Liabilities:Card",
            ],
        );
        app.restore(&snapshot);
        // Expenses:Food is gone; the insertion point lands on Income:Salary.
        assert_eq!(selected(&app), Some(2));
    }

    #[test]
    fn restore_keeps_viewport_height() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        app.balance.nav.viewport_height = 12;
        let snapshot = app.snapshot();

        let mut app = next_app(&ctx, ACCOUNTS);
        app.restore(&snapshot);
        assert_eq!(app.balance.nav.viewport_height, 12);
    }

    #[test]
    fn restore_recomputes_search_matches() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        app.update(Message::Balance(BalanceMessage::Search(
            SearchMessage::StartModal,
        )));
        for c in "assets".chars() {
            app.update(Message::Balance(BalanceMessage::Search(
                SearchMessage::Push(c),
            )));
        }
        app.update(Message::Balance(BalanceMessage::Search(
            SearchMessage::Submit,
        ))); // fixed
        assert_eq!(
            app.balance.search.active.as_ref().unwrap().matched_rows(),
            [0, 1]
        );
        app.balance.search.last = "salary".to_owned();
        let snapshot = app.snapshot();

        let mut app = next_app(&ctx, &["Assets:Bank", "Income:Salary"]);
        app.restore(&snapshot);
        let search = app.balance.search.active.as_ref().unwrap();
        assert_eq!(search.intent.input, "assets");
        assert_eq!(search.matched_rows(), [0]);
        // Origin is clamped into the new row range.
        assert!(search.intent.origin < 2);
        assert_eq!(&app.balance.search.last, "salary");
    }

    #[test]
    fn restore_requests_register_requery() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        let account = ctx.account("Assets:Cash").unwrap();
        let mut nav = TableNav::new(5);
        nav.select_item(3);
        app.screen = register_screen(account, nav);
        let snapshot = app.snapshot();

        let mut app = next_app(&ctx, ACCOUNTS);
        let got = app.restore(&snapshot);
        assert_matches!(
            got,
            Some((scope, register)) if scope.display_name() == "Assets:Cash" && register.cursor() == 3
        );
        // The screen stays on balance until the caller queries the rows and
        // opens the register via `show_register_at`.
        assert!(matches!(app.screen, Screen::Balance));
        assert_eq!(app.error_toast, None);
    }

    #[test]
    fn restore_register_account_vanished_falls_back() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        let account = ctx.account("Assets:Cash").unwrap();
        app.screen = register_screen(account, TableNav::new(0));
        let snapshot = app.snapshot();

        let mut app = next_app(&ctx, &["Assets:Bank", "Income:Salary"]);
        let got = app.restore(&snapshot);
        assert_matches!(got, None);
        assert!(matches!(app.screen, Screen::Balance));
        assert_matches!(&app.error_toast, Some(_));
    }

    /// A register snapshot of `Assets:Cash` at entry `cursor`, without a search.
    fn cursor_at(cursor: usize) -> RegisterSnapshot {
        RegisterSnapshot {
            scope: OwnedRegisterScope::Single("Assets:Cash".to_owned()),
            cursor,
            search: None,
        }
    }

    /// Three register rows with payees `a`, `b`, `c`.
    fn abc_rows<'ctx>() -> Vec<RegisterRow<'ctx>> {
        ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, payee)| RegisterRow {
                date: NaiveDate::from_ymd_opt(2024, 1, i as u32 + 1).unwrap(),
                payee: (*payee).to_owned(),
                amount: Amount::zero(),
                total: Amount::zero(),
            })
            .collect()
    }

    fn register_search(app: &mut App<'_>, pattern: &str) {
        app.update(Message::Register(RegisterMessage::Search(
            SearchMessage::StartModal,
        )));
        for c in pattern.chars() {
            app.update(Message::Register(RegisterMessage::Search(
                SearchMessage::Push(c),
            )));
        }
        app.update(Message::Register(RegisterMessage::Search(
            SearchMessage::Submit,
        )));
    }

    /// The register keeps its own search history, separate from the balance
    /// one, and it outlives a single drill-in.
    #[test]
    fn register_search_history_is_per_screen_and_survives_leaving() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let scope = RegisterScope::Single(account);
        let mut app = app_no_rows();
        app.balance.search.last = "assets".to_owned();

        app.show_register(scope, abc_rows());
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        assert_eq!(&view.search.last, "");
        register_search(&mut app, "b");
        app.update(Message::Register(RegisterMessage::Leave));
        assert_eq!(&app.balance.search.last, "assets");

        app.show_register(scope, abc_rows());
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        assert_eq!(&view.search.last, "b");
        assert!(view.search.active.is_none());
    }

    fn toggle_syntax(app: &mut App<'_>) {
        app.update(Message::ToggleSearchSyntax);
    }

    /// The search syntax is the session's: `M-m` on the register holds on the
    /// balance screen and on registers opened later, and survives a reload.
    #[test]
    fn search_syntax_is_the_sessions() {
        let arena = Bump::new();
        let translator = Translator::migemo(crate::ui::migemo::tests::tiny_dict());
        let (ctx, app) = make_balance_app(&arena, ACCOUNTS);
        let mut app = app.with_search(&translator, SearchSyntax::Migemo);
        let scope = RegisterScope::Single(ctx.account("Assets:Cash").unwrap());
        app.show_register(scope, abc_rows());
        register_search(&mut app, "c");
        toggle_syntax(&mut app);
        assert_eq!(app.search_syntax, SearchSyntax::Regex);
        assert_eq!(app.shown_search_syntax(), Some(SearchSyntax::Regex));
        // The register's search matched again, in the new syntax.
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        assert_eq!(view.search.active.as_ref().unwrap().matched_rows(), [2]);

        app.update(Message::Register(RegisterMessage::Leave));
        assert_eq!(app.search_syntax, SearchSyntax::Regex);
        app.show_register(scope, abc_rows());
        assert_eq!(app.search_syntax, SearchSyntax::Regex);

        let snapshot = app.snapshot();
        let mut next = next_app(&ctx, ACCOUNTS).with_search(&translator, SearchSyntax::Migemo);
        next.restore(&snapshot);
        assert_eq!(next.search_syntax, SearchSyntax::Regex);
    }

    /// Without migemo there is no syntax to switch or show: every pattern is
    /// a regex, even when the session was asked to start in migemo syntax.
    #[test]
    fn search_syntax_is_regex_without_migemo() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let mut app = app_no_rows().with_search(Translator::PLAIN, SearchSyntax::Migemo);
        assert_eq!(app.search_syntax, SearchSyntax::Regex);
        assert_eq!(app.shown_search_syntax(), None);

        app.show_register(RegisterScope::Single(account), abc_rows());
        register_search(&mut app, "c");
        toggle_syntax(&mut app);
        assert_eq!(app.search_syntax, SearchSyntax::Regex);
    }

    #[test]
    fn register_search_survives_reload() {
        let arena = Bump::new();
        let (ctx, mut app) = make_balance_app(&arena, ACCOUNTS);
        let scope = RegisterScope::Single(ctx.account("Assets:Cash").unwrap());
        app.show_register(scope, abc_rows());
        register_search(&mut app, "c");
        let snapshot = app.snapshot();

        let mut app = next_app(&ctx, ACCOUNTS);
        let (scope, register) = app.restore(&snapshot).expect("register reopens");
        app.show_register_at(scope, abc_rows(), register);
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        let search = view.search.active.as_ref().expect("search restored");
        assert_eq!(search.intent.input, "c");
        assert_eq!(search.matched_rows(), [2]);
        assert_eq!(&view.search.last, "c");
    }

    #[test]
    fn show_register_at_clamps_index() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let rows: Vec<RegisterRow<'_>> = (0..3)
            .map(|i| RegisterRow {
                date: NaiveDate::from_ymd_opt(2024, 1, i + 1).unwrap(),
                payee: "payee".to_owned(),
                amount: Amount::zero(),
                total: Amount::zero(),
            })
            .collect();

        let mut app = app_no_rows();
        let scope = RegisterScope::Single(account);
        app.show_register_at(scope, rows.clone(), &cursor_at(10));
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        assert_eq!(view.nav.selected_item(), Some(2));

        app.show_register_at(scope, rows, &cursor_at(1));
        let view = assert_matches!(&app.screen, Screen::Register(view) => view);
        assert_eq!(view.nav.selected_item(), Some(1));
    }

    #[test]
    fn request_quit_from_register_does_not_open_overlay() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let mut app = app_no_rows();
        app.screen = register_screen(account, TableNav::new(0));
        assert!(app.update(Message::RequestQuit).is_none());
        // From register, q/Esc leaves to balance (mapped at the event layer)
        // rather than opening the quit overlay.
        assert_eq!(app.overlay, None);
    }
}
