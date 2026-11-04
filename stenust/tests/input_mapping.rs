use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{AddEntryState, AppFlow, Model};
use stenust::app::text_input::EditOp;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

fn key_kind(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
    let mut event = KeyEvent::from(code);
    event.kind = kind;
    event
}

#[test]
fn browsing_arrows_and_vim_keys_map_to_menu_navigation() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('j'))),
        Some(Message::MenuDown)
    );
    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::MenuUp));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('k'))),
        Some(Message::MenuUp)
    );
}

#[test]
fn enter_activates_and_q_or_esc_quit() {
    let model = Model::default();
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::MenuActivate)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::Quit)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Quit));
}

#[test]
fn unmapped_key_yields_nothing() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Char('z'))), None);
}

#[test]
fn non_press_key_events_are_ignored() {
    let model = Model::default();
    assert_eq!(
        map_key(&model, key_kind(KeyCode::Down, KeyEventKind::Release)),
        None
    );
    assert_eq!(
        map_key(&model, key_kind(KeyCode::Down, KeyEventKind::Repeat)),
        Some(Message::MenuDown)
    );
}

#[test]
fn add_menu_keys_navigate_and_cancel() {
    let model = Model {
        flow: AppFlow::AddMenu { selection: 0 },
        ..Model::default()
    };
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::MenuActivate)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::Quit)
    );
}

#[test]
fn add_entry_treats_q_as_a_typed_character() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::EditInput(EditOp::Insert('q')))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('a'))),
        Some(Message::EditInput(EditOp::Insert('a')))
    );
}

#[test]
fn add_entry_maps_editing_keys() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Backspace)),
        Some(Message::EditInput(EditOp::Backspace))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Left)),
        Some(Message::EditInput(EditOp::Left))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Tab)),
        Some(Message::ToggleField)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::ConfirmEntry)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}

fn searching_model() -> Model {
    Model {
        flow: AppFlow::Searching(stenust::app::model::SearchState::default()),
        ..Model::default()
    }
}

#[test]
fn esc_leaves_search_instead_of_quitting() {
    let model = searching_model();

    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}

#[test]
fn letters_are_typed_into_the_search_field_including_q() {
    let model = searching_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::EditInput(EditOp::Insert('q')))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('a'))),
        Some(Message::EditInput(EditOp::Insert('a')))
    );
}

#[test]
fn vertical_arrows_scroll_and_horizontal_arrows_move_the_cursor() {
    let model = searching_model();

    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::ScrollUp));
    assert_eq!(
        map_key(&model, key(KeyCode::Down)),
        Some(Message::ScrollDown)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Left)),
        Some(Message::EditInput(EditOp::Left))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Right)),
        Some(Message::EditInput(EditOp::Right))
    );
}

#[test]
fn page_keys_scroll_by_a_page() {
    let model = searching_model();

    assert_eq!(
        map_key(&model, key(KeyCode::PageUp)),
        Some(Message::ScrollPageUp)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::PageDown)),
        Some(Message::ScrollPageDown)
    );
}

#[test]
fn search_editing_keys_are_forwarded_to_the_text_input() {
    let model = searching_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Backspace)),
        Some(Message::EditInput(EditOp::Backspace))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Home)),
        Some(Message::EditInput(EditOp::Home))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::End)),
        Some(Message::EditInput(EditOp::End))
    );
}

fn reviewing_model() -> Model {
    Model {
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Model::default()
    }
}

#[test]
fn review_arrows_and_vim_keys_navigate_the_menu() {
    let model = reviewing_model();

    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::MenuUp));
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('k'))),
        Some(Message::MenuUp)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('j'))),
        Some(Message::MenuDown)
    );
}

#[test]
fn review_page_keys_scroll_by_a_page() {
    let model = reviewing_model();

    assert_eq!(
        map_key(&model, key(KeyCode::PageUp)),
        Some(Message::ScrollPageUp)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::PageDown)),
        Some(Message::ScrollPageDown)
    );
}

#[test]
fn review_enter_activates_and_esc_cancels() {
    let model = reviewing_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::MenuActivate)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}

#[test]
fn q_does_not_quit_while_a_batch_is_pending() {
    let model = reviewing_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        None,
        "quitting here would discard the pending batch silently"
    );
}

fn ctrl(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, crossterm::event::KeyModifiers::CONTROL)
}

fn plural_model() -> Model {
    Model {
        flow: AppFlow::SuggestingPlural(stenust::app::model::PluralState::default()),
        ..Model::default()
    }
}

#[test]
fn ctrl_arrows_drive_the_pipeline_and_the_suggestions() {
    let model = plural_model();

    assert_eq!(
        map_key(&model, ctrl(KeyCode::Right)),
        Some(Message::SkipFlexao)
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Left)),
        Some(Message::PreviousFlexao)
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Down)),
        Some(Message::NextSuggestion)
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Up)),
        Some(Message::PreviousSuggestion)
    );
}

#[test]
fn hyphen_and_plus_are_typed_not_treated_as_navigation() {
    let model = plural_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Char('-'))),
        Some(Message::EditInput(EditOp::Insert('-'))),
        "the hyphen is a steno character and must stay typeable"
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('+'))),
        Some(Message::EditInput(EditOp::Insert('+'))),
        "plus is also typed, not used for navigation"
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Down)),
        Some(Message::NextSuggestion),
        "suggestion navigation lives on Ctrl+Down, not on a bare key"
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Up)),
        Some(Message::PreviousSuggestion),
        "suggestion navigation lives on Ctrl+Up, not on a bare key"
    );
}

#[test]
fn bare_arrows_still_move_the_text_cursor() {
    let model = plural_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Left)),
        Some(Message::EditInput(EditOp::Left))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Right)),
        Some(Message::EditInput(EditOp::Right))
    );
}

#[test]
fn enter_accepts_the_suggestion_and_tab_switches_column() {
    let model = plural_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::AdvanceFlexao)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Tab)),
        Some(Message::ToggleField)
    );
}

#[test]
fn esc_aborts_the_plural_step() {
    let model = plural_model();

    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}

#[test]
fn feminine_step_maps_the_esteira_keys() {
    use crossterm::event::KeyModifiers;
    let model = Model {
        flow: AppFlow::SuggestingFeminine(stenust::app::model::FeminineState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(Message::AdvanceFeminino)
    );
    assert_eq!(
        map_key(&model, KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL)),
        Some(Message::SkipFeminino)
    );
    assert_eq!(
        map_key(&model, KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL)),
        Some(Message::PreviousFeminino)
    );
    assert_eq!(
        map_key(&model, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(Message::Cancel)
    );
}

#[test]
fn conjugation_keys_map_to_esteira_messages() {
    use stenust::app::model::ConjugationState;
    let model = Model {
        flow: AppFlow::ConjugatingVerb(ConjugationState::default()),
        ..Default::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::AdvanceConjugacao)
    );
    assert_eq!(
        map_key(
            &model,
            KeyEvent::new(KeyCode::Right, crossterm::event::KeyModifiers::CONTROL)
        ),
        Some(Message::SkipConjugacao)
    );
    assert_eq!(
        map_key(
            &model,
            KeyEvent::new(KeyCode::Left, crossterm::event::KeyModifiers::CONTROL)
        ),
        Some(Message::PreviousConjugacao)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
    assert_eq!(
        map_key(&model, key(KeyCode::Tab)),
        Some(Message::ToggleField)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('a'))),
        Some(Message::EditInput(EditOp::Insert('a')))
    );
}

#[test]
fn ctrl_up_and_down_walk_the_candidates_in_the_conjugation_esteira() {
    use stenust::app::model::ConjugationState;
    let model = Model {
        flow: AppFlow::ConjugatingVerb(ConjugationState::default()),
        ..Model::default()
    };

    assert_eq!(
        map_key(&model, ctrl(KeyCode::Down)),
        Some(Message::NextSuggestion)
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Up)),
        Some(Message::PreviousSuggestion)
    );
}

#[test]
fn tab_toggles_the_steno_form_in_search() {
    let model = searching_model();
    assert_eq!(
        map_key(&model, key(KeyCode::Tab)),
        Some(Message::ToggleStenoForm)
    );
}
