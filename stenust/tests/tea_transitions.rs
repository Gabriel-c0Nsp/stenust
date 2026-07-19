use stenust::app::message::Message;
use stenust::app::model::{AddEntryState, AppFlow, Model, RunningState};
use stenust::app::text_input::TextInput;
use stenust::app::update::update;
use stenust::domain::entry::WordCategory;

#[test]
fn quit_message_stops_the_run_loop() {
    let model = update(Model::default(), Message::Quit);

    assert_eq!(model.running_state, RunningState::Done);
}

#[test]
fn start_add_entry_opens_the_add_menu() {
    let model = update(Model::default(), Message::StartAddEntry);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn typing_steno_updates_the_add_entry_state() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    let model = update(model, Message::InputSteno("KAT".to_string()));
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.steno.value(), "KAT"),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn selecting_the_verb_category_is_recorded() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.category, Some(WordCategory::Verb)),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn skip_flexao_advances_the_pipeline_without_inserting() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    let entries_before = start.dictionary.len();

    let model = update(start, Message::SkipFlexao);

    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.flexao_index, 1),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
    assert_eq!(model.dictionary.len(), entries_before);
}

#[test]
fn confirm_entry_inserts_into_the_dictionary() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = update(start, Message::ConfirmEntry);

    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
}

#[test]
fn confirm_entry_runs_reactive_conflict_detection() {
    let mut dictionary = stenust::domain::dictionary::Dictionary::default();
    dictionary.insert("KAT", "gato");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gata"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = update(start, Message::ConfirmEntry);

    assert!(
        !model.conflicts.is_empty(),
        "inserting a conflicting steno must surface a conflict"
    );
}

#[test]
fn updating_the_search_query_filters_reactively() {
    let model = update(Model::default(), Message::StartSearch);
    let model = update(model, Message::UpdateSearchQuery("gat".to_string()));

    assert!(matches!(model.flow, AppFlow::Searching));
    assert_eq!(model.search_query, "gat");
}

#[test]
fn cancel_returns_to_browsing() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::Cancel);

    assert_eq!(model.flow, AppFlow::Browsing);
}

#[test]
fn cancel_from_adding_entry_returns_to_add_menu_and_clears_conflicts() {
    let mut dictionary = stenust::domain::dictionary::Dictionary::default();
    dictionary.insert("KAT", "gato");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gata"),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = update(start, Message::ConfirmEntry);
    assert!(!model.conflicts.is_empty());

    let model = update(model, Message::Cancel);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
    assert!(model.conflicts.is_empty());
}

#[test]
fn add_menu_navigation_wraps_around() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    match model.flow {
        AppFlow::AddMenu { selection } => assert_eq!(selection, 0),
        other => panic!("expected AddMenu, got {other:?}"),
    }
}

#[test]
fn add_menu_substantivo_enters_adding_entry_as_noun() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuActivate);
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.category, Some(WordCategory::Noun)),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn add_menu_voltar_returns_to_browsing() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuActivate);
    assert_eq!(model.flow, AppFlow::Browsing);
}

#[test]
fn menu_down_advances_selection_with_wraparound() {
    let model = update(Model::default(), Message::MenuDown);
    assert_eq!(model.menu_selection, 1);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    assert_eq!(model.menu_selection, 0);
}

#[test]
fn menu_up_wraps_to_the_last_item() {
    let model = update(Model::default(), Message::MenuUp);
    assert_eq!(model.menu_selection, 2);
}

#[test]
fn activating_adicionar_enters_the_add_flow() {
    let model = update(Model::default(), Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn activating_buscar_enters_search() {
    let start = Model {
        menu_selection: 1,
        ..Model::default()
    };
    let model = update(start, Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::Searching));
}

#[test]
fn activating_sair_stops_the_run_loop() {
    let start = Model {
        menu_selection: 2,
        ..Model::default()
    };
    let model = update(start, Message::MenuActivate);
    assert_eq!(model.running_state, RunningState::Done);
}

#[test]
fn edit_input_types_into_the_focused_field() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    let model = update(
        model,
        Message::EditInput(stenust::app::text_input::EditOp::Insert('K')),
    );
    let model = update(
        model,
        Message::EditInput(stenust::app::text_input::EditOp::Insert('A')),
    );
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.steno.value(), "KA"),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn toggle_field_moves_typing_to_the_translation() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    let model = update(model, Message::ToggleField);
    let model = update(
        model,
        Message::EditInput(stenust::app::text_input::EditOp::Insert('x')),
    );
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "");
            assert_eq!(state.translation.value(), "x");
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn confirm_entry_blocks_and_keeps_editing_when_conflicting() {
    let mut dictionary = stenust::domain::dictionary::Dictionary::default();
    dictionary.insert("KAT", "gato");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gata"),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = update(start, Message::ConfirmEntry);

    assert!(!model.conflicts.is_empty());
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
}

#[test]
fn confirm_entry_without_conflict_returns_to_add_menu() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = update(start, Message::ConfirmEntry);

    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}
