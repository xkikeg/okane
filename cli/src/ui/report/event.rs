//! Event loop and keyboard handling for the TUI.
//!
//! Architecture follows The Elm Architecture (see
//! <https://ratatui.rs/concepts/application-patterns/the-elm-architecture/>):
//! key events are translated into [`Message`]s by [`key_to_message`] (a pure
//! function that consults the current screen/overlay), [`App::update`] applies
//! them, and any returned [`Command`] is handed to [`super::fulfill`] — the
//! single place that owns the mutable resources (the `Ledger`) the pure state
//! machine cannot touch. What is left here is the select: draw, read a key,
//! route it.

use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use okane_core::report::ReportContext;
use okane_core::report::query::Ledger;
use ratatui::DefaultTerminal;

use crate::ui::keys::is_ctrl;
use crate::ui::table::key_to_nav;

use super::app::{App, Message, Screen};
use super::fulfill::{self, Fulfilled};
use super::overlay::Overlay;
use super::render;

const POLL_TIMEOUT: Duration = Duration::from_millis(250);

/// Why the event loop returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RunOutcome {
    /// The user quit.
    Quit,
    /// The user asked for a reload; the session loop in [`super::run_ui`]
    /// fulfills it by tearing this session down and rebuilding from scratch.
    Reload,
}

/// Runs the event loop until the user quits or asks for a reload.
pub(super) fn run<'ctx>(
    terminal: &mut DefaultTerminal,
    app: &mut App<'ctx>,
    ledger: &mut Ledger<'ctx>,
    ctx: &mut ReportContext<'ctx>,
) -> anyhow::Result<RunOutcome> {
    while !app.should_quit {
        terminal.draw(|frame| render::draw(frame, app, &*ctx))?;
        if event::poll(POLL_TIMEOUT)?
            && let Event::Key(key) = event::read()?
            && let Some(msg) = key_to_message(app, key)
            && let Some(cmd) = app.update(msg)
            && fulfill::fulfill(cmd, app, ledger, ctx) == Fulfilled::Reload
        {
            return Ok(RunOutcome::Reload);
        }
    }
    Ok(RunOutcome::Quit)
}

/// Pure: translate a raw `KeyEvent` into a [`Message`] given the current
/// screen and overlay. Returns `None` when the key is unmapped.
pub(super) fn key_to_message(app: &App<'_>, key: KeyEvent) -> Option<Message> {
    // crossterm on Windows emits both Press and Release; act on Press
    // (and `Repeat`, treated like Press) to avoid double handling.
    if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
        return None;
    }
    let ctrl = is_ctrl(key.modifiers);

    // Ctrl-C always quits — even through an open overlay.
    if ctrl && matches!(key.code, KeyCode::Char('c')) {
        return Some(Message::QuitImmediate);
    }

    match &app.overlay {
        Some(Overlay::QuitConfirm) => {
            return match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                    Some(Message::ConfirmQuit)
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc | KeyCode::Char('q') => {
                    Some(Message::DismissOverlay)
                }
                _ => None,
            };
        }
        // Scrolling mirrors the table navigation keys so the modal needs no new
        // muscle memory. `r`/`F5` retry the load without a dismiss step; `q`
        // goes straight to the quit prompt.
        Some(Overlay::Error(_)) => {
            if let Some(cmd) = key_to_nav(key) {
                return Some(Message::OverlayScroll(cmd.into()));
            }
            return match key.code {
                KeyCode::Esc | KeyCode::Enter => Some(Message::DismissOverlay),
                KeyCode::Char('q') => Some(Message::RequestQuit),
                KeyCode::Char('r') | KeyCode::F(5) => Some(Message::Reload),
                _ => None,
            };
        }
        // The help scrolls the same way, but every way out of it closes it —
        // `q` included: it is read and dismissed, never a place to quit from.
        Some(Overlay::Help(_)) => {
            if let Some(cmd) = key_to_nav(key) {
                return Some(Message::OverlayScroll(cmd.into()));
            }
            return match key.code {
                KeyCode::Esc
                | KeyCode::Enter
                | KeyCode::Char('q')
                | KeyCode::Char('?')
                | KeyCode::F(1) => Some(Message::DismissOverlay),
                _ => None,
            };
        }
        // The form is typed into, so it takes every key it can use — including
        // the letters that navigate the screen underneath.
        Some(Overlay::Options(form)) => return form.key_to_message(key).map(Message::Form),
        None => {}
    }

    // `M-m` switches the session's search syntax while a search is up, in
    // every phase, like `M-m` of Emacs' migemo.el in isearch. Only with
    // migemo, so that without it the key is what it always was.
    if key.code == KeyCode::Char('m')
        && key.modifiers.contains(KeyModifiers::ALT)
        && app.translator.has_migemo()
        && app.is_searching()
    {
        return Some(Message::ToggleSearchSyntax);
    }

    // Each screen owns its own keys; the focused component maps them to its
    // message type. Keys it doesn't consume fall through to the global keys
    // below (quit, reload), which is how e.g. `q` on balance reaches the quit
    // prompt while `q` on register leaves the screen.
    let routed = match &app.screen {
        Screen::Balance => app.balance.key_to_message(key).map(Message::Balance),
        Screen::Register(view) => view.key_to_message(key).map(Message::Register),
    };
    if let Some(msg) = routed {
        return Some(msg);
    }

    // Global keys, for whatever the focused component left unmapped.
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Message::RequestQuit),
        KeyCode::Char('r') | KeyCode::F(5) => Some(Message::Reload),
        KeyCode::Char('?') | KeyCode::F(1) => Some(Message::ShowHelp),
        KeyCode::Char('.') => Some(Message::ShowOptions),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use bumpalo::Bump;
    use crossterm::event::KeyModifiers;

    use okane_core::report::Account;

    use crate::ui::table::{NavCommand, TableNav};

    use super::super::balance::BalanceMessage;
    use super::super::form::FormMessage;
    use super::super::overlay::{ScrollDelta, TextPopup};
    use super::super::register::{RegisterMessage, RegisterScope, RegisterView};
    use super::super::search::{
        Search, SearchDirection, SearchIntent, SearchMatch, SearchMessage, SearchMode, SearchPhase,
        SearchState, SearchSyntax, Translator,
    };
    use super::super::testing::{make_account, query_state};

    /// A single-account register screen for `account`, empty rows.
    fn register_screen<'ctx>(account: Account<'ctx>) -> Screen<'ctx> {
        Screen::Register(Box::new(RegisterView {
            scope: RegisterScope::Single(account),
            rows: Vec::new(),
            nav: TableNav::new(0),
            col_widths: None,
            search: SearchState::default(),
        }))
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl_key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    fn app<'ctx>() -> App<'ctx> {
        App::new("test".to_owned(), Vec::new(), query_state())
    }

    #[test]
    fn balance_keys_route_to_the_balance_component() {
        let app = app();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Down)),
            Some(Message::Balance(BalanceMessage::Nav(NavCommand::Down)))
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('k'))),
            Some(Message::Balance(BalanceMessage::Nav(NavCommand::Up)))
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Enter)),
            Some(Message::Balance(BalanceMessage::OpenRegister))
        );
    }

    #[test]
    fn register_keys_route_to_the_register_component() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        app.screen = register_screen(account);
        assert_eq!(
            key_to_message(&app, key(KeyCode::Down)),
            Some(Message::Register(RegisterMessage::Nav(NavCommand::Down)))
        );
    }

    #[test]
    fn balance_q_requests_quit_confirmation() {
        let app = app();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('q'))),
            Some(Message::RequestQuit)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Esc)),
            Some(Message::RequestQuit)
        );
    }

    #[test]
    fn register_q_routes_to_leave() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        app.screen = register_screen(account);
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('q'))),
            Some(Message::Register(RegisterMessage::Leave))
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Esc)),
            Some(Message::Register(RegisterMessage::Leave))
        );
    }

    #[test]
    fn register_enter_is_unmapped() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        app.screen = register_screen(account);
        assert_eq!(key_to_message(&app, key(KeyCode::Enter)), None);
    }

    #[test]
    fn ctrl_c_always_quits() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
        app.overlay = Some(Overlay::QuitConfirm);
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
        app.overlay = None;
        app.screen = register_screen(account);
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
    }

    #[test]
    fn overlay_y_confirms_n_dismisses() {
        let mut app = app();
        app.overlay = Some(Overlay::QuitConfirm);
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('y'))),
            Some(Message::ConfirmQuit)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('Y'))),
            Some(Message::ConfirmQuit)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Enter)),
            Some(Message::ConfirmQuit)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('n'))),
            Some(Message::DismissOverlay)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Esc)),
            Some(Message::DismissOverlay)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('q'))),
            Some(Message::DismissOverlay)
        );
    }

    fn app_with_error_modal<'ctx>() -> App<'ctx> {
        let mut app = app();
        app.overlay = Some(Overlay::Error(TextPopup::new(
            "failed to load test.ledger".to_owned(),
            vec!["boom".to_owned()],
        )));
        app
    }

    #[test]
    fn error_overlay_scroll_keys() {
        let app = app_with_error_modal();
        for (k, delta) in [
            (key(KeyCode::Char('j')), ScrollDelta::Lines(1)),
            (key(KeyCode::Down), ScrollDelta::Lines(1)),
            (ctrl_key('n'), ScrollDelta::Lines(1)),
            (key(KeyCode::Char('k')), ScrollDelta::Lines(-1)),
            (key(KeyCode::Up), ScrollDelta::Lines(-1)),
            (ctrl_key('p'), ScrollDelta::Lines(-1)),
            (key(KeyCode::PageDown), ScrollDelta::Pages(1)),
            (ctrl_key('f'), ScrollDelta::Pages(1)),
            (key(KeyCode::PageUp), ScrollDelta::Pages(-1)),
            (ctrl_key('b'), ScrollDelta::Pages(-1)),
            (key(KeyCode::Char('g')), ScrollDelta::Top),
            (key(KeyCode::Home), ScrollDelta::Top),
            (key(KeyCode::Char('G')), ScrollDelta::Bottom),
            (key(KeyCode::End), ScrollDelta::Bottom),
        ] {
            assert_eq!(
                key_to_message(&app, k),
                Some(Message::OverlayScroll(delta)),
                "{k:?}"
            );
        }
    }

    #[test]
    fn error_overlay_dismiss_and_quit_keys() {
        let app = app_with_error_modal();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Esc)),
            Some(Message::DismissOverlay)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Enter)),
            Some(Message::DismissOverlay)
        );
        // Unlike the quit prompt, `q` here means quit, matching the normal
        // balance screen.
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('q'))),
            Some(Message::RequestQuit)
        );
    }

    /// Retrying straight from the modal — contrast with
    /// [`r_during_quit_overlay_is_unmapped`].
    #[test]
    fn error_overlay_r_and_f5_reload() {
        let app = app_with_error_modal();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('r'))),
            Some(Message::Reload)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::F(5))),
            Some(Message::Reload)
        );
    }

    #[test]
    fn error_overlay_swallows_other_keys() {
        let app = app_with_error_modal();
        assert_eq!(key_to_message(&app, key(KeyCode::Char('/'))), None);
        assert_eq!(key_to_message(&app, key(KeyCode::Char('y'))), None);
        assert_eq!(key_to_message(&app, ctrl_key('s')), None);
    }

    #[test]
    fn ctrl_c_quits_through_the_error_modal() {
        let app = app_with_error_modal();
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
    }

    fn fixed_search() -> Search {
        Search {
            intent: SearchIntent {
                mode: SearchMode::Modal(SearchPhase::Fixed),
                dir: SearchDirection::Forward,
                input: "a".to_owned(),
                no_previous: false,
                origin: 0,
            },
            matches: Some(Ok(SearchMatch::from(vec![0]))),
        }
    }

    fn search_in(mode: SearchMode) -> Search {
        let mut search = fixed_search();
        search.intent.mode = mode;
        search
    }

    fn alt_key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
    }

    /// `M-m` switches the session's search syntax in every phase of a search,
    /// on both screens, and only with migemo: without it, or with no search
    /// up, the key is what it was before.
    #[test]
    fn alt_m_toggles_the_search_syntax_only_with_migemo() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:Cash");
        let migemo = Translator::migemo(crate::ui::migemo::tests::tiny_dict());
        let toggle = Some(Message::ToggleSearchSyntax);
        for mode in [
            SearchMode::Modal(SearchPhase::Incremental),
            SearchMode::Modal(SearchPhase::Fixed),
            SearchMode::Interactive,
        ] {
            let mut balance = app().with_search(&migemo, SearchSyntax::Migemo);
            assert_ne!(key_to_message(&balance, alt_key('m')), toggle);
            balance.balance.search.active = Some(search_in(mode));
            assert_eq!(key_to_message(&balance, alt_key('m')), toggle, "{mode:?}");

            let mut register = app().with_search(&migemo, SearchSyntax::Migemo);
            register.screen = register_screen(account);
            if let Screen::Register(view) = &mut register.screen {
                view.search.active = Some(search_in(mode));
            }
            assert_eq!(key_to_message(&register, alt_key('m')), toggle, "{mode:?}");

            let mut plain = app();
            plain.balance.search.active = Some(search_in(mode));
            assert_ne!(key_to_message(&plain, alt_key('m')), toggle, "{mode:?}");
        }
    }

    #[test]
    fn key_release_is_ignored() {
        let app = app();
        let release =
            KeyEvent::new_with_kind(KeyCode::Down, KeyModifiers::NONE, KeyEventKind::Release);
        assert_eq!(key_to_message(&app, release), None);
    }

    #[test]
    fn plain_r_and_f5_reload_on_both_screens() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('r'))),
            Some(Message::Reload)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::F(5))),
            Some(Message::Reload)
        );
        app.screen = register_screen(account);
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('r'))),
            Some(Message::Reload)
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::F(5))),
            Some(Message::Reload)
        );
    }

    #[test]
    fn r_during_fixed_search_reloads() {
        let mut app = app();
        app.balance.search.active = Some(fixed_search());
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('r'))),
            Some(Message::Reload)
        );
    }

    #[test]
    fn question_mark_and_f1_show_the_help_on_both_screens() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        for key in [key(KeyCode::Char('?')), key(KeyCode::F(1))] {
            assert_eq!(
                key_to_message(&app, key),
                Some(Message::ShowHelp),
                "{key:?}"
            );
        }
        app.screen = register_screen(account);
        for key in [key(KeyCode::Char('?')), key(KeyCode::F(1))] {
            assert_eq!(
                key_to_message(&app, key),
                Some(Message::ShowHelp),
                "{key:?}"
            );
        }
    }

    #[test]
    fn dot_opens_the_query_options_on_both_screens() {
        let arena = Bump::new();
        let (_ctx, account) = make_account(&arena, "Assets:A");
        let mut app = app();
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('.'))),
            Some(Message::ShowOptions)
        );
        app.screen = register_screen(account);
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('.'))),
            Some(Message::ShowOptions)
        );
    }

    /// A `.` typed into a search is a `.` — the search owns every key while it
    /// is being edited, the same way the options form does.
    #[test]
    fn dot_during_an_incremental_search_is_typed() {
        let mut app = app();
        app.update(Message::Balance(BalanceMessage::Search(
            SearchMessage::StartModal,
        )));
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('.'))),
            Some(Message::Balance(BalanceMessage::Search(
                SearchMessage::Push('.')
            )))
        );
    }

    fn app_with_options_form<'ctx>() -> App<'ctx> {
        let mut app = app();
        app.update(Message::ShowOptions);
        app
    }

    /// The form is typed into, so the keys that navigate and quit the screen
    /// under it become text — which is why it has to take them all.
    #[test]
    fn options_form_takes_the_screen_keys_as_text() {
        let app = app_with_options_form();
        for c in ['j', 'k', 'q', 'r', 't', '/', '.'] {
            assert_eq!(
                key_to_message(&app, key(KeyCode::Char(c))),
                Some(Message::Form(FormMessage::Push(c))),
                "{c:?}"
            );
        }
        assert_eq!(
            key_to_message(&app, key(KeyCode::Tab)),
            Some(Message::Form(FormMessage::FocusNext))
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Enter)),
            Some(Message::Form(FormMessage::Submit))
        );
        assert_eq!(
            key_to_message(&app, key(KeyCode::Esc)),
            Some(Message::Form(FormMessage::Cancel))
        );
    }

    /// The one key that still gets through: the session is quittable from
    /// anywhere.
    #[test]
    fn ctrl_c_quits_through_the_options_form() {
        let app = app_with_options_form();
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
    }

    /// Typing `?` into a search is typing a `?`, not asking for help.
    #[test]
    fn question_mark_during_an_incremental_search_is_typed() {
        let mut app = app();
        app.update(Message::Balance(BalanceMessage::Search(
            SearchMessage::StartModal,
        )));
        assert_eq!(
            key_to_message(&app, key(KeyCode::Char('?'))),
            Some(Message::Balance(BalanceMessage::Search(
                SearchMessage::Push('?')
            )))
        );
    }

    fn app_with_help<'ctx>() -> App<'ctx> {
        let mut app = app();
        app.update(Message::ShowHelp);
        app
    }

    #[test]
    fn help_overlay_scrolls_with_the_navigation_keys() {
        let app = app_with_help();
        for (k, delta) in [
            (key(KeyCode::Char('j')), ScrollDelta::Lines(1)),
            (key(KeyCode::PageDown), ScrollDelta::Pages(1)),
            (key(KeyCode::Char('G')), ScrollDelta::Bottom),
            (key(KeyCode::Char('g')), ScrollDelta::Top),
        ] {
            assert_eq!(
                key_to_message(&app, k),
                Some(Message::OverlayScroll(delta)),
                "{k:?}"
            );
        }
    }

    /// Unlike the error modal, `q` here closes the help rather than quitting:
    /// it is a page to read and leave, never a place to quit from.
    #[test]
    fn every_way_out_of_the_help_closes_it() {
        let app = app_with_help();
        for k in [
            key(KeyCode::Esc),
            key(KeyCode::Enter),
            key(KeyCode::Char('q')),
            key(KeyCode::Char('?')),
            key(KeyCode::F(1)),
        ] {
            assert_eq!(
                key_to_message(&app, k),
                Some(Message::DismissOverlay),
                "{k:?}"
            );
        }
    }

    #[test]
    fn help_overlay_swallows_other_keys() {
        let app = app_with_help();
        assert_eq!(key_to_message(&app, key(KeyCode::Char('/'))), None);
        assert_eq!(key_to_message(&app, key(KeyCode::Char('t'))), None);
        assert_eq!(key_to_message(&app, key(KeyCode::Char('r'))), None);
    }

    #[test]
    fn ctrl_c_quits_through_the_help() {
        let app = app_with_help();
        assert_eq!(
            key_to_message(&app, ctrl_key('c')),
            Some(Message::QuitImmediate)
        );
    }

    #[test]
    fn r_during_quit_overlay_is_unmapped() {
        let mut app = app();
        app.overlay = Some(Overlay::QuitConfirm);
        assert_eq!(key_to_message(&app, key(KeyCode::Char('r'))), None);
        assert_eq!(key_to_message(&app, key(KeyCode::F(5))), None);
    }
}
