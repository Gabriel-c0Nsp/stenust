use stenust::app::effect::Effect;
use stenust::app::message::Message;
use stenust::app::model::{
    AddEntryState, AddField, AppFlow, ConjugationState, Model, RunningState, VerbStep,
};
use stenust::app::text_input::{EditOp, TextInput};
use stenust::app::update::update;
use stenust::domain::conjugation::{ConjugationTable, FlexaoSlot};
use stenust::domain::dictionary::Dictionary;
use stenust::domain::entry::{Entry, WordCategory};
use stenust::domain::steno::StenoForm;

fn apply(model: Model, message: Message) -> Model {
    update(model, message).0
}

#[test]
fn quit_message_stops_the_run_loop() {
    let model = apply(Model::default(), Message::Quit);

    assert_eq!(model.running_state, RunningState::Done);
}

#[test]
fn start_add_entry_opens_the_add_menu() {
    let model = apply(Model::default(), Message::StartAddEntry);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn typing_steno_updates_the_add_entry_state() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuActivate);
    let model = apply(model, Message::InputSteno("KAT".to_string()));
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.steno.value(), "KAT"),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn selecting_the_verb_category_is_recorded() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuActivate);
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.category, Some(WordCategory::Verb)),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn skip_flexao_reaches_the_review_without_staging_a_plural() {
    let start = noun_at_plural_step();
    let staged_before = start.pending.len();

    let model = apply(start, Message::SkipFlexao);

    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(
        model.pending.len(),
        staged_before,
        "skipping must not add the plural to the batch"
    );
}

#[test]
fn confirm_entry_stages_the_entry_without_writing() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(
        effect, None,
        "confirming stages, it must not request a save"
    );
    assert_eq!(
        model.dictionary.get("KAT"),
        None,
        "nothing reaches the dictionary before Salvar"
    );
    assert_eq!(model.pending, vec![Entry::new("KAT", "gato")]);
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

    let model = apply(start, Message::ConfirmEntry);

    assert!(
        !model.conflicts.is_empty(),
        "inserting a conflicting steno must surface a conflict"
    );
}

#[test]
fn cancel_returns_to_browsing() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::Cancel);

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

    let model = apply(start, Message::ConfirmEntry);
    assert!(!model.conflicts.is_empty());

    let model = apply(model, Message::Cancel);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
    assert!(model.conflicts.is_empty());
}

#[test]
fn add_menu_navigation_wraps_around() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);
    match model.flow {
        AppFlow::AddMenu { selection } => assert_eq!(selection, 0),
        other => panic!("expected AddMenu, got {other:?}"),
    }
}

#[test]
fn add_menu_substantivo_enters_adding_entry_as_noun() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuActivate);
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.category, Some(WordCategory::Noun)),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn add_menu_voltar_returns_to_browsing() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuActivate);
    assert_eq!(model.flow, AppFlow::Browsing);
}

#[test]
fn menu_down_advances_selection_with_wraparound() {
    let model = apply(Model::default(), Message::MenuDown);
    assert_eq!(model.menu_selection, 1);
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);
    assert_eq!(model.menu_selection, 0);
}

#[test]
fn menu_up_wraps_to_the_last_item() {
    let model = apply(Model::default(), Message::MenuUp);
    assert_eq!(model.menu_selection, 2);
}

#[test]
fn activating_adicionar_enters_the_add_flow() {
    let model = apply(Model::default(), Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn activating_buscar_enters_search() {
    let start = Model {
        menu_selection: 1,
        ..Model::default()
    };
    let model = apply(start, Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::Searching(_)));
}

#[test]
fn activating_sair_stops_the_run_loop() {
    let start = Model {
        menu_selection: 2,
        ..Model::default()
    };
    let model = apply(start, Message::MenuActivate);
    assert_eq!(model.running_state, RunningState::Done);
}

#[test]
fn edit_input_types_into_the_focused_field() {
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuActivate);
    let model = apply(
        model,
        Message::EditInput(stenust::app::text_input::EditOp::Insert('K')),
    );
    let model = apply(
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
    let model = apply(Model::default(), Message::StartAddEntry);
    let model = apply(model, Message::MenuActivate);
    let model = apply(model, Message::ToggleField);
    let model = apply(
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

    let model = apply(start, Message::ConfirmEntry);

    assert!(!model.conflicts.is_empty());
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
}

#[test]
fn confirm_entry_without_conflict_starts_the_conjugation_esteira_for_a_verb() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Verb),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = apply(start, Message::ConfirmEntry);

    match model.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert!(!state.flexoes.is_empty());
            assert_eq!(state.index, 0);
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
        }
        other => panic!("expected ConjugatingVerb, got {other:?}"),
    }
}

#[test]
fn confirming_a_clean_entry_requests_no_save() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            ..Default::default()
        }),
        ..Model::default()
    };

    let (model, effect) = update(model, Message::ConfirmEntry);

    assert_eq!(
        effect, None,
        "nothing is written until the user picks Salvar"
    );
    assert_eq!(model.dictionary.get("KAT"), None);
}

#[test]
fn confirming_a_conflicting_entry_requests_no_save() {
    let mut dictionary = stenust::domain::dictionary::Dictionary::default();
    dictionary.insert("KAT", "gata");
    let model = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            ..Default::default()
        }),
        ..Model::default()
    };

    let (model, effect) = update(model, Message::ConfirmEntry);

    assert_eq!(
        effect, None,
        "a conflict blocks the insert, so there is nothing to save"
    );
    assert_eq!(model.dictionary.get("KAT"), Some("gata"));
    assert!(
        model.pending.is_empty(),
        "a blocked entry must not be staged"
    );
}

#[test]
fn navigation_messages_request_no_effect() {
    let (_, effect) = update(Model::default(), Message::MenuDown);

    assert_eq!(effect, None);
}

#[test]
fn confirm_entry_with_both_fields_empty_inserts_nothing() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    let entries_before = start.dictionary.len();

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(effect, None, "an empty entry must not request a save");
    assert_eq!(model.dictionary.len(), entries_before);
    assert!(
        model.conflicts.is_empty(),
        "an empty entry must not be reported as a conflict"
    );
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert!(
        model.pending.is_empty(),
        "a blocked entry must not be staged"
    );
}

#[test]
fn confirm_entry_with_empty_steno_and_filled_translation_inserts_nothing() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            translation: TextInput::new("gato"),
            ..Default::default()
        }),
        ..Model::default()
    };
    let entries_before = start.dictionary.len();

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(effect, None, "an empty steno must not request a save");
    assert_eq!(model.dictionary.len(), entries_before);
    assert!(
        model.conflicts.is_empty(),
        "an empty steno must not be reported as a conflict"
    );
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert!(
        model.pending.is_empty(),
        "a blocked entry must not be staged"
    );
}

#[test]
fn confirm_entry_with_filled_steno_and_empty_translation_inserts_nothing() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            ..Default::default()
        }),
        ..Model::default()
    };
    let entries_before = start.dictionary.len();

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(effect, None, "an empty translation must not request a save");
    assert_eq!(model.dictionary.len(), entries_before);
    assert!(
        model.conflicts.is_empty(),
        "an empty translation must not be reported as a conflict"
    );
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert!(
        model.pending.is_empty(),
        "a blocked entry must not be staged"
    );
}

#[test]
fn confirm_entry_with_whitespace_only_values_inserts_nothing() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("   "),
            translation: TextInput::new("  "),
            ..Default::default()
        }),
        ..Model::default()
    };
    let entries_before = start.dictionary.len();

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(
        effect, None,
        "whitespace-only values must not request a save"
    );
    assert_eq!(model.dictionary.len(), entries_before);
    assert!(
        model.conflicts.is_empty(),
        "whitespace-only values must not be reported as a conflict"
    );
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
    assert!(
        model.pending.is_empty(),
        "a blocked entry must not be staged"
    );
}

#[test]
fn confirming_an_incomplete_entry_keeps_an_existing_conflict_visible() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            ..Default::default()
        }),
        ..Model::default()
    };
    let start = apply(start, Message::EditInput(EditOp::Left));
    assert!(
        !start.conflicts.is_empty(),
        "setup expects the reducer to have detected the conflict"
    );

    let (model, effect) = update(start, Message::ConfirmEntry);

    assert_eq!(effect, None);
    assert!(
        !model.conflicts.is_empty(),
        "confirming an incomplete entry changes nothing, so the warning must stay"
    );
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
}

fn searching_state(model: &Model) -> &stenust::app::model::SearchState {
    match &model.flow {
        AppFlow::Searching(state) => state,
        other => panic!("expected Searching, got {other:?}"),
    }
}

fn model_with_dictionary() -> Model {
    Model {
        dictionary: Dictionary::from_pairs([
            ("KAT", "gato"),
            ("KATS", "gatos"),
            ("KAU", "cao"),
            ("KOR", "correr"),
        ]),
        ..Model::default()
    }
}

#[test]
fn entering_search_lists_the_whole_dictionary() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    assert_eq!(searching_state(&model).results, vec![0, 1, 2, 3]);
}

#[test]
fn activating_the_search_menu_item_also_lists_everything() {
    let mut model = model_with_dictionary();
    model.menu_selection = 1;

    let model = apply(model, Message::MenuActivate);

    assert_eq!(searching_state(&model).results, vec![0, 1, 2, 3]);
}

#[test]
fn typing_filters_the_results() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('g')));
    let model = apply(model, Message::EditInput(EditOp::Insert('a')));
    let model = apply(model, Message::EditInput(EditOp::Insert('t')));

    let state = searching_state(&model);
    assert_eq!(state.query.value(), "gat");
    assert_eq!(state.results, vec![0, 1]);
}

#[test]
fn typing_resets_the_scroll() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::EditInput(EditOp::Insert('g')));

    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn cursor_movement_leaves_the_scroll_unchanged() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::EditInput(EditOp::Left));
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::EditInput(EditOp::Home));
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::EditInput(EditOp::End));
    assert_eq!(searching_state(&model).scroll, 1);
}

#[test]
fn scrolling_stops_at_both_ends() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    let model = apply(model, Message::ScrollUp);
    assert_eq!(searching_state(&model).scroll, 0);

    let model = apply(model, Message::ScrollPageDown);
    assert_eq!(searching_state(&model).scroll, 3);

    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 3);
}

#[test]
fn scrolling_an_empty_result_set_stays_at_zero() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('z')));
    assert!(searching_state(&model).results.is_empty());

    let model = apply(model, Message::ScrollDown);

    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn cancel_leaves_search_without_quitting_the_app() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    let model = apply(model, Message::Cancel);

    assert_eq!(model.flow, AppFlow::Browsing);
    assert_eq!(model.running_state, RunningState::Running);
}

fn reviewing_model() -> Model {
    Model {
        pending: vec![Entry::new("KAT", "gato")],
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Verb),
            scroll: 0,
            verb_raiz: None,
        },
        ..Model::default()
    }
}

#[test]
fn saving_writes_the_whole_batch_and_requests_a_save() {
    let model = reviewing_model();

    let (model, effect) = update(model, Message::MenuActivate);

    assert_eq!(effect, Some(Effect::SaveDictionary));
    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
    assert!(model.pending.is_empty(), "the batch is consumed by saving");
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn going_back_to_edit_returns_the_entry_to_the_fields() {
    let model = Model {
        pending: vec![Entry::new("KAT", "gato")],
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Noun),
            scroll: 0,
            verb_raiz: None,
        },
        ..Model::default()
    };
    let model = apply(model, Message::MenuDown);

    let (model, effect) = update(model, Message::MenuActivate);

    assert_eq!(effect, None, "going back writes nothing");
    assert!(
        model.pending.is_empty(),
        "the entry leaves the batch so confirming again does not duplicate it"
    );
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn cancelling_discards_the_batch_without_writing() {
    let model = reviewing_model();
    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuDown);

    let (model, effect) = update(model, Message::MenuActivate);

    assert_eq!(effect, None, "cancelling must never request a save");
    assert!(model.pending.is_empty());
    assert_eq!(model.dictionary.get("KAT"), None);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn esc_on_the_review_screen_discards_the_batch() {
    let model = reviewing_model();

    let (model, effect) = update(model, Message::Cancel);

    assert_eq!(effect, None);
    assert!(model.pending.is_empty());
    assert_eq!(model.dictionary.get("KAT"), None);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn review_menu_navigation_wraps_around() {
    let model = reviewing_model();

    let model = apply(model, Message::MenuUp);
    assert_eq!(
        model.flow,
        AppFlow::ReviewingBatch {
            selection: 2,
            category: Some(WordCategory::Verb),
            scroll: 0,
            verb_raiz: None,
        }
    );

    let model = apply(model, Message::MenuDown);
    assert_eq!(
        model.flow,
        AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Verb),
            scroll: 0,
            verb_raiz: None,
        }
    );
}

fn noun_at_plural_step() -> Model {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };
    let model = apply(start, Message::ConfirmEntry);
    apply(model, Message::SkipFeminino)
}

fn plural_state(model: &Model) -> &stenust::app::model::PluralState {
    match &model.flow {
        AppFlow::SuggestingPlural(state) => state,
        other => panic!("expected SuggestingPlural, got {other:?}"),
    }
}

#[test]
fn confirming_a_noun_opens_the_plural_step_with_candidates() {
    let model = noun_at_plural_step();

    let state = plural_state(&model);
    assert_eq!(state.steno_candidates, vec!["KATS"]);
    assert_eq!(state.word_candidates, vec!["gatos"]);
    assert_eq!(state.steno.value(), "KATS");
    assert_eq!(state.translation.value(), "gatos");
    assert_eq!(model.pending.len(), 1, "the base entry is already staged");
}

#[test]
fn accepting_the_plural_stages_it_and_reaches_the_review() {
    let model = apply(noun_at_plural_step(), Message::AdvanceFlexao);

    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(
        model.pending,
        vec![
            stenust::domain::entry::Entry::new("KAT", "gato"),
            stenust::domain::entry::Entry::new("KATS", "gatos"),
        ]
    );
}

#[test]
fn stepping_back_unstages_the_base_entry() {
    let model = apply(noun_at_plural_step(), Message::PreviousFlexao);

    assert!(
        model.pending.is_empty(),
        "stepping back pops what the step produced"
    );
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn accepting_a_plural_with_a_next_singular_opens_a_second_plural_step() {
    use stenust::app::model::PluralState;
    let start = Model {
        flow: AppFlow::SuggestingPlural(PluralState {
            steno: TextInput::new("KATS"),
            translation: TextInput::new("gatos"),
            steno_candidates: vec!["KATS".to_string()],
            word_candidates: vec!["gatos".to_string()],
            steno_index: 0,
            word_index: 0,
            focused: AddField::default(),
            category: Some(WordCategory::Noun),
            base: ("KAT".to_string(), "gato".to_string()),
            next_singular: Some(("KAT*".to_string(), "gata".to_string())),
        }),
        ..Model::default()
    };

    let model = apply(start, Message::AdvanceFlexao);

    match &model.flow {
        AppFlow::SuggestingPlural(state) => {
            assert_eq!(state.translation.value(), "gatas");
            assert_eq!(state.next_singular, None);
            assert_eq!(state.base, ("KAT".to_string(), "gato".to_string()));
        }
        other => panic!("expected a second SuggestingPlural, got {other:?}"),
    }
    assert_eq!(model.pending, vec![Entry::new("KATS", "gatos")]);
}

#[test]
fn skipping_a_plural_with_a_next_singular_opens_a_second_plural_step() {
    use stenust::app::model::PluralState;
    let start = Model {
        flow: AppFlow::SuggestingPlural(PluralState {
            steno: TextInput::new("KATS"),
            translation: TextInput::new("gatos"),
            steno_candidates: vec!["KATS".to_string()],
            word_candidates: vec!["gatos".to_string()],
            steno_index: 0,
            word_index: 0,
            focused: AddField::default(),
            category: Some(WordCategory::Noun),
            base: ("KAT".to_string(), "gato".to_string()),
            next_singular: Some(("KAT*".to_string(), "gata".to_string())),
        }),
        ..Model::default()
    };

    let model = apply(start, Message::SkipFlexao);

    match &model.flow {
        AppFlow::SuggestingPlural(state) => {
            assert_eq!(state.translation.value(), "gatas");
            assert_eq!(state.next_singular, None);
        }
        other => panic!("expected a second SuggestingPlural, got {other:?}"),
    }
    assert!(model.pending.is_empty(), "skipping stages nothing");
}

#[test]
fn stepping_back_from_the_plural_clears_the_batch_and_re_edits_the_base() {
    use stenust::app::model::PluralState;
    let start = Model {
        pending: vec![Entry::new("KAT", "gato"), Entry::new("KAT*", "gata")],
        flow: AppFlow::SuggestingPlural(PluralState {
            steno: TextInput::new("KATS"),
            translation: TextInput::new("gatos"),
            steno_candidates: vec!["KATS".to_string()],
            word_candidates: vec!["gatos".to_string()],
            steno_index: 0,
            word_index: 0,
            focused: AddField::default(),
            category: Some(WordCategory::Noun),
            base: ("KAT".to_string(), "gato".to_string()),
            next_singular: None,
        }),
        ..Model::default()
    };

    let model = apply(start, Message::PreviousFlexao);

    assert!(
        model.pending.is_empty(),
        "stepping back clears the whole batch"
    );
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn suggestion_navigation_moves_the_focused_column_and_fills_its_field() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("SKTAOD"),
            translation: TextInput::new("cidadão"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };
    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);
    let model = apply(model, Message::ToggleField);

    let model = apply(model, Message::NextSuggestion);

    let state = plural_state(&model);
    assert_eq!(state.word_index, 1);
    assert_eq!(state.translation.value(), "cidadãos");
    assert_eq!(state.steno_index, 0, "the unfocused column must not move");
}

#[test]
fn suggestion_navigation_wraps_around() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("SKTAOD"),
            translation: TextInput::new("cidadão"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };
    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);
    let model = apply(model, Message::ToggleField);

    let model = apply(model, Message::PreviousSuggestion);

    assert_eq!(plural_state(&model).word_index, 2);
}

#[test]
fn a_conflicting_plural_blocks_the_step() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KATS", "gatas");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };
    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);
    let model = apply(model, Message::EditInput(EditOp::End));

    assert!(!model.conflicts.is_empty(), "the suggested plural clashes");

    let model = apply(model, Message::AdvanceFlexao);

    assert!(
        matches!(model.flow, AppFlow::SuggestingPlural(_)),
        "a conflict keeps the user on the step"
    );
    assert_eq!(model.pending.len(), 1, "only the base is staged");
}

#[test]
fn a_plural_clashing_with_the_base_entry_is_caught() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };
    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);
    let model = apply(model, Message::EditInput(EditOp::Backspace));

    assert!(
        !model.conflicts.is_empty(),
        "KAT is staged but not written, and detect_conflict_in must still see it"
    );
}

#[test]
fn cancelling_the_plural_step_discards_the_whole_batch() {
    let model = apply(noun_at_plural_step(), Message::Cancel);

    assert!(model.pending.is_empty());
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn voltar_a_editar_from_a_noun_batch_re_edits_the_base() {
    let model = apply(noun_at_plural_step(), Message::AdvanceFlexao);
    assert_eq!(
        model.pending.len(),
        2,
        "setup expects both the base and the plural to be staged"
    );

    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuActivate);

    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
    assert!(
        model.pending.is_empty(),
        "Voltar a Editar clears the whole batch, not just the last staged entry"
    );
}

#[test]
fn voltar_a_editar_from_a_four_form_feminine_batch_re_edits_the_base() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::AdvanceFeminino);
    let model = apply(model, Message::AdvanceFlexao);
    let model = apply(model, Message::AdvanceFlexao);
    assert_eq!(
        model.pending.len(),
        4,
        "setup expects the base, feminine, base plural and feminine plural all staged"
    );
    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));

    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuActivate);

    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KTR");
            assert_eq!(state.translation.value(), "Doutor");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
    assert!(
        model.pending.is_empty(),
        "Voltar a Editar clears the whole four-form batch"
    );
}

#[test]
fn voltar_a_editar_with_only_the_base_staged_still_reopens_the_editor() {
    let model = Model {
        pending: vec![Entry::new("KAT", "gato")],
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Noun),
            scroll: 0,
            verb_raiz: None,
        },
        ..Model::default()
    };

    let model = apply(model, Message::MenuDown);
    let model = apply(model, Message::MenuActivate);

    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("single-entry batches must keep reopening AddingEntry, got {other:?}"),
    }
    assert!(
        model.pending.is_empty(),
        "the only staged entry leaves the batch when its step reopens"
    );
}

#[test]
fn confirming_a_noun_detects_conflicts_in_the_suggested_plural_on_arrival() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KATS", "gatas");

    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KAT"),
            translation: TextInput::new("gato"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);

    assert!(
        !model.conflicts.is_empty(),
        "the suggested plural KATS/gatos must show a conflict warning on arrival, before the user touches a key"
    );
}

fn verb_entry(steno: &str, word: &str, table: ConjugationTable) -> Model {
    Model {
        conjugation: table,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new(steno),
            translation: TextInput::new(word),
            category: Some(WordCategory::Verb),
            focused: AddField::Steno,
        }),
        ..Default::default()
    }
}

fn verb_model(table: ConjugationTable) -> Model {
    verb_entry("-R", "reclamo", table)
}

fn type_text(model: Model, text: &str) -> Model {
    text.chars().fold(model, |m, c| {
        apply(m, Message::EditInput(EditOp::Insert(c)))
    })
}

fn conjugation_state(model: &Model) -> &ConjugationState {
    match &model.flow {
        AppFlow::ConjugatingVerb(state) => state,
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

fn at_substantivacao(model: Model) -> Model {
    let model = apply(model, Message::ConfirmEntry);
    let model = apply(model, Message::AdvanceConjugacao);
    apply(model, Message::AdvanceConjugacao)
}

fn at_plural(word: &str) -> Model {
    let model = type_text(at_substantivacao(verb_model(two_slot_table())), word);
    apply(model, Message::AdvanceConjugacao)
}

fn two_slot_table() -> ConjugationTable {
    ConjugationTable {
        slots: vec![
            FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
            FlexaoSlot::new("preterito_eu", "{^raiz}ei", "{raiz}/*EU"),
        ],
    }
}

#[test]
fn confirming_a_verb_starts_the_conjugation_esteira() {
    let (model, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    match model.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.flexoes.len(), 2);
            assert_eq!(state.index, 0);
            assert_eq!(state.steno.value(), "-R");
            assert_eq!(state.translation.value(), "reclamo");
            assert!(model.pending.is_empty());
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn accepting_each_flexao_fills_the_batch_and_reaches_review() {
    let (m, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::SkipConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(
        m.pending,
        vec![
            Entry::new("-R", "reclamo"),
            Entry::new("-R/*EU", "reclamei")
        ]
    );
}

#[test]
fn skipping_a_flexao_leaves_it_out_of_the_batch() {
    let (m, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::SkipConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::SkipConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(m.pending, vec![Entry::new("-R/*EU", "reclamei")]);
}

#[test]
fn going_back_pops_the_last_decision() {
    let (m, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::PreviousConjugacao);
    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.index, 0);
            assert!(state.decided.is_empty());
            assert_eq!(state.steno.value(), "-R");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn a_sibling_conflict_blocks_accepting() {
    let table = ConjugationTable {
        slots: vec![
            FlexaoSlot::new("a", "{raiz}", "{raiz}"),
            FlexaoSlot::new("b", "{^raiz}x", "{raiz}"),
        ],
    };
    let (m, _) = update(verb_model(table), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    assert!(!m.conflicts.is_empty());
    assert!(matches!(m.flow, AppFlow::ConjugatingVerb(_)));
    assert_eq!(m.pending.len(), 0);
}

#[test]
fn aborting_the_esteira_clears_the_batch_and_returns_to_add_menu() {
    let (m, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::Cancel);
    assert!(matches!(m.flow, AppFlow::AddMenu { .. }));
    assert!(m.pending.is_empty());
}

#[test]
fn re_editing_a_verb_batch_rebuilds_the_esteira() {
    let m = Model {
        conjugation: two_slot_table(),
        pending: vec![
            Entry::new("-R", "reclamo"),
            Entry::new("-R/*EU", "reclamei"),
        ],
        flow: AppFlow::ReviewingBatch {
            selection: 1,
            category: Some(WordCategory::Verb),
            scroll: 0,
            verb_raiz: Some(("reclamo".to_string(), "-R".to_string())),
        },
        ..Default::default()
    };
    let (m2, effect) = update(m, Message::MenuActivate);
    assert!(effect.is_none());
    match m2.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.index, 0);
            assert!(state.decided.is_empty());
            assert_eq!(state.flexoes.len(), 2);
            assert_eq!(state.raiz_word, "reclamo");
            assert_eq!(state.raiz_steno, "-R");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
    assert!(m2.pending.is_empty());
}

#[test]
fn re_editing_a_verb_batch_after_skipping_presente_eu_rebuilds_from_the_original_raiz() {
    let (m, _) = update(verb_model(two_slot_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::SkipConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::SkipConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));

    let m = apply(m, Message::MenuDown);
    let (m2, effect) = update(m, Message::MenuActivate);

    assert!(effect.is_none());
    match m2.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(
                state.flexoes[0].words[0], "reclamo",
                "the rebuilt esteira must start from the original raiz, not the accepted preterito_eu"
            );
            assert_eq!(state.flexoes[0].steno, "-R");
            assert_eq!(state.raiz_word, "reclamo");
            assert_eq!(state.raiz_steno, "-R");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
    assert!(m2.pending.is_empty());
}

#[test]
fn review_scroll_clamps_within_the_batch() {
    let pending: Vec<Entry> = (0..12)
        .map(|i| Entry::new(format!("-R{i}"), format!("p{i}")))
        .collect();
    let model = Model {
        pending,
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Default::default()
    };
    let (up, _) = update(model, Message::ScrollPageUp);
    match up.flow {
        AppFlow::ReviewingBatch { scroll, .. } => assert_eq!(scroll, 0),
        other => panic!("{other:?}"),
    }
    let model2 = Model {
        pending: (0..12)
            .map(|i| Entry::new(format!("-R{i}"), format!("p{i}")))
            .collect(),
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Default::default()
    };
    let (down, _) = update(model2, Message::ScrollPageDown);
    match down.flow {
        AppFlow::ReviewingBatch { scroll, .. } => assert_eq!(scroll, 10),
        other => panic!("{other:?}"),
    }
    let (down_again, _) = update(down, Message::ScrollPageDown);
    match down_again.flow {
        AppFlow::ReviewingBatch { scroll, .. } => {
            assert_eq!(scroll, 11, "must clamp at pending.len() - 1")
        }
        other => panic!("{other:?}"),
    }
}

fn masculine_noun_editor(steno: &str, word: &str) -> Model {
    Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new(steno),
            translation: TextInput::new(word),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    }
}

#[test]
fn confirming_a_masculine_noun_opens_the_feminine_step() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );

    match &model.flow {
        AppFlow::SuggestingFeminine(state) => {
            assert_eq!(state.translation.value(), "Doutora");
            assert_eq!(
                state.steno.value(),
                stenust::domain::feminize::feminize_steno("KTR")
            );
            assert_eq!(state.base, ("KTR".to_string(), "Doutor".to_string()));
        }
        other => panic!("expected SuggestingFeminine, got {other:?}"),
    }
    assert_eq!(model.pending, vec![Entry::new("KTR", "Doutor")]);
}

#[test]
fn a_noun_ending_in_a_skips_straight_to_the_plural_step() {
    let model = apply(masculine_noun_editor("KAS", "casa"), Message::ConfirmEntry);
    assert!(matches!(model.flow, AppFlow::SuggestingPlural(_)));
}

#[test]
fn confirm_entry_strips_whitespace_from_the_staged_steno() {
    let model = apply(masculine_noun_editor("KA T", "casa"), Message::ConfirmEntry);

    assert_eq!(model.pending, vec![Entry::new("KAT", "casa")]);
    match &model.flow {
        AppFlow::SuggestingPlural(state) => {
            assert!(
                state.steno_candidates.iter().all(|c| !c.contains(' ')),
                "the plural candidates must build on the whitespace-stripped base steno"
            );
        }
        other => panic!("expected SuggestingPlural, got {other:?}"),
    }
}

#[test]
fn accepting_the_feminine_stages_it_and_queues_its_plural() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::AdvanceFeminino);

    match &model.flow {
        AppFlow::SuggestingPlural(state) => {
            assert_eq!(state.base, ("KTR".to_string(), "Doutor".to_string()));
            assert_eq!(
                state.next_singular,
                Some((
                    stenust::domain::feminize::feminize_steno("KTR"),
                    "Doutora".to_string()
                ))
            );
        }
        other => panic!("expected the base plural step, got {other:?}"),
    }
    assert_eq!(
        model.pending,
        vec![
            Entry::new("KTR", "Doutor"),
            Entry::new(stenust::domain::feminize::feminize_steno("KTR"), "Doutora"),
        ]
    );
}

#[test]
fn skipping_the_feminine_goes_to_the_base_plural_without_a_next_singular() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::SkipFeminino);

    match &model.flow {
        AppFlow::SuggestingPlural(state) => assert_eq!(state.next_singular, None),
        other => panic!("expected the base plural step, got {other:?}"),
    }
    assert_eq!(model.pending, vec![Entry::new("KTR", "Doutor")]);
}

#[test]
fn the_full_feminine_flow_produces_the_four_forms() {
    use stenust::domain::pluralize::pluralize_word;
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::AdvanceFeminino);
    let model = apply(model, Message::AdvanceFlexao);
    let model = apply(model, Message::AdvanceFlexao);

    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));
    let words: Vec<&str> = model
        .pending
        .iter()
        .map(|e| e.translation.as_str())
        .collect();
    let base_plural = pluralize_word("Doutor")[0].clone();
    let fem_plural = pluralize_word("Doutora")[0].clone();
    assert_eq!(
        words,
        vec![
            "Doutor",
            "Doutora",
            base_plural.as_str(),
            fem_plural.as_str()
        ]
    );
}

#[test]
fn stepping_back_from_the_feminine_clears_the_batch_and_re_edits_the_base() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::PreviousFeminino);

    assert!(model.pending.is_empty());
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KTR");
            assert_eq!(state.translation.value(), "Doutor");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}

#[test]
fn cancelling_the_feminine_step_discards_the_batch() {
    let model = apply(
        masculine_noun_editor("KTR", "Doutor"),
        Message::ConfirmEntry,
    );
    let model = apply(model, Message::Cancel);

    assert!(model.pending.is_empty());
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn the_feminine_is_checked_against_the_dictionary_on_arrival() {
    let mut dictionary = Dictionary::default();
    dictionary.insert(stenust::domain::feminize::feminize_steno("KTR"), "outra");
    let start = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("KTR"),
            translation: TextInput::new("Doutor"),
            category: Some(WordCategory::Noun),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = apply(start, Message::ConfirmEntry);

    assert!(
        !model.conflicts.is_empty(),
        "the suggested feminine clashes with a dictionary entry on arrival"
    );
}

fn gerundio_table() -> ConjugationTable {
    ConjugationTable {
        slots: vec![
            FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
            FlexaoSlot::with_alternatives(
                "gerundio",
                &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
                "{raiz}/*D",
            ),
        ],
    }
}

#[test]
fn the_gerundio_step_loads_every_candidate_word() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(
                state.word_candidates,
                vec!["reclamando", "reclamendo", "reclamindo"]
            );
            assert_eq!(state.word_index, 0);
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.steno.value(), "-R/*D");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn navigating_candidates_changes_the_word_and_leaves_the_steno_alone() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::NextSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamendo");
            assert_eq!(state.word_index, 1);
            assert_eq!(state.steno.value(), "-R/*D");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn navigating_candidates_with_the_steno_focused_does_nothing() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::ToggleField);
    let (m, _) = update(m, Message::NextSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.word_index, 0);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn going_back_a_step_reloads_the_candidates_from_scratch() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::NextSuggestion);
    let (m, _) = update(m, Message::PreviousConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.word_index, 0);
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.word_candidates.len(), 3);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn arriving_at_a_step_with_candidates_focuses_the_word_field() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);

    match &m.flow {
        AppFlow::ConjugatingVerb(state) => assert_eq!(state.focused, AddField::Translation),
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }

    let (m, _) = update(m, Message::NextSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamendo");
            assert_eq!(state.word_index, 1);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn candidate_navigation_wraps_around_at_the_gerundio_step() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::PreviousSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamindo");
            assert_eq!(state.word_index, 2);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn the_esteira_ends_at_the_substantivacao_step() {
    let m = at_substantivacao(verb_model(two_slot_table()));
    let state = conjugation_state(&m);
    assert_eq!(state.current_step(), Some(VerbStep::Substantivacao));
    assert_eq!(state.index, 2);
    assert_eq!(state.total_steps(), 4);
    assert_eq!(state.steno.value(), "-RS");
    assert_eq!(state.translation.value(), "");
    assert!(state.word_candidates.is_empty());
    assert_eq!(state.focused, AddField::Translation);
    assert!(m.conflicts.is_empty());
}

#[test]
fn an_empty_word_does_not_accept_the_substantivacao() {
    let m = at_substantivacao(verb_model(two_slot_table()));
    let m = apply(m, Message::AdvanceConjugacao);
    assert_eq!(
        conjugation_state(&m).current_step(),
        Some(VerbStep::Substantivacao)
    );
    assert!(m.pending.is_empty());
}

#[test]
fn a_mapped_substantivacao_steno_conflicts_on_arrival() {
    let mut m = verb_model(two_slot_table());
    m.dictionary.insert("-RS", "reclame");
    let m = at_substantivacao(m);
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.conflicts[0].steno, "-RS");
    assert_eq!(m.conflicts[0].existing_translation, "reclame");
}

#[test]
fn a_root_ending_in_s_conflicts_with_its_presente_eu() {
    let m = at_substantivacao(verb_entry("ST-S", "estabeleço", two_slot_table()));
    assert_eq!(conjugation_state(&m).steno.value(), "ST-S");
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.conflicts[0].existing_translation, "estabeleço");
}

#[test]
fn skipping_the_substantivacao_ends_the_esteira_without_its_plural() {
    let m = at_substantivacao(verb_model(two_slot_table()));
    let m = apply(m, Message::SkipConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(
        m.pending,
        vec![
            Entry::new("-R", "reclamo"),
            Entry::new("-R/*EU", "reclamei")
        ]
    );
}

#[test]
fn accepting_the_substantivacao_opens_its_plural() {
    let m = at_plural("reclamação");
    let state = conjugation_state(&m);
    assert_eq!(state.current_step(), Some(VerbStep::PluralSubstantivacao));
    assert_eq!(state.index, 3);
    assert_eq!(state.steno.value(), "-RSZ");
    assert_eq!(state.translation.value(), "reclamações");
    assert_eq!(state.word_candidates, vec!["reclamações"]);
    assert_eq!(state.focused, AddField::Translation);
}

#[test]
fn accepting_the_plural_stages_both_substantivacao_entries() {
    let m = apply(at_plural("reclamação"), Message::AdvanceConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(
        m.pending[2..],
        [
            Entry::new("-RS", "reclamação"),
            Entry::new("-RSZ", "reclamações")
        ]
    );
}

#[test]
fn skipping_the_plural_keeps_the_substantivacao() {
    let m = apply(at_plural("reclamação"), Message::SkipConjugacao);
    assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(m.pending.len(), 3);
    assert_eq!(m.pending.last(), Some(&Entry::new("-RS", "reclamação")));
}

#[test]
fn the_plural_follows_an_edited_substantivacao() {
    let m = at_substantivacao(verb_model(two_slot_table()));
    let m = apply(m, Message::ToggleField);
    let m = apply(m, Message::EditInput(EditOp::Backspace));
    let m = type_text(m, "BS");
    let m = apply(m, Message::ToggleField);
    let m = type_text(m, "cidadão");
    let m = apply(m, Message::AdvanceConjugacao);
    let state = conjugation_state(&m);
    assert_eq!(state.steno.value(), "-RBSZ");
    assert_eq!(
        state.word_candidates,
        vec!["cidadões", "cidadãos", "cidadães"]
    );
}

#[test]
fn re_editing_a_verb_batch_reaches_the_substantivacao_again() {
    let m = apply(
        at_substantivacao(verb_model(two_slot_table())),
        Message::SkipConjugacao,
    );
    let m = apply(m, Message::MenuDown);
    let m = apply(m, Message::MenuActivate);
    let m = apply(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::AdvanceConjugacao);
    let state = conjugation_state(&m);
    assert_eq!(state.current_step(), Some(VerbStep::Substantivacao));
    assert_eq!(state.steno.value(), "-RS");
}

#[test]
fn a_verb_without_enabled_flexoes_has_no_esteira() {
    let m = apply(
        verb_model(ConjugationTable { slots: vec![] }),
        Message::ConfirmEntry,
    );
    assert!(matches!(m.flow, AppFlow::AddMenu { .. }));
}

#[test]
fn spaces_around_a_typed_word_are_dropped_when_accepting() {
    let m = at_plural(" reclamação ");
    assert_eq!(conjugation_state(&m).translation.value(), "reclamações");
    let m = apply(m, Message::AdvanceConjugacao);
    assert_eq!(m.pending[2], Entry::new("-RS", "reclamação"));
}

#[test]
fn a_mapped_plural_steno_conflicts_on_arrival() {
    let mut m = verb_model(two_slot_table());
    m.dictionary.insert("-RSZ", "reclames");
    let m = type_text(at_substantivacao(m), "reclamação");
    let m = apply(m, Message::AdvanceConjugacao);
    assert_eq!(m.conflicts.len(), 1);
    assert_eq!(m.conflicts[0].steno, "-RSZ");
}

#[test]
fn aborting_at_the_plural_discards_the_whole_batch() {
    let m = apply(at_plural("reclamação"), Message::Cancel);
    assert!(matches!(m.flow, AppFlow::AddMenu { .. }));
    assert!(m.pending.is_empty());
}

#[test]
fn going_back_from_the_plural_restores_the_typed_substantivacao() {
    let m = apply(at_plural("reclamação"), Message::PreviousConjugacao);
    let state = conjugation_state(&m);
    assert_eq!(state.current_step(), Some(VerbStep::Substantivacao));
    assert_eq!(state.steno.value(), "-RS");
    assert_eq!(state.translation.value(), "reclamação");
    assert_eq!(state.decided.len(), 2);
}

#[test]
fn going_back_restores_an_edited_flexao() {
    let m = apply(verb_model(two_slot_table()), Message::ConfirmEntry);
    let m = apply(m, Message::ToggleField);
    let m = type_text(m, "x");
    let m = apply(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::PreviousConjugacao);
    assert_eq!(conjugation_state(&m).translation.value(), "reclamox");
}

#[test]
fn going_back_to_a_skipped_flexao_shows_its_suggestion() {
    let m = apply(verb_model(two_slot_table()), Message::ConfirmEntry);
    let m = apply(m, Message::SkipConjugacao);
    let m = apply(m, Message::PreviousConjugacao);
    let state = conjugation_state(&m);
    assert_eq!(state.steno.value(), "-R");
    assert_eq!(state.translation.value(), "reclamo");
}

#[test]
fn going_back_to_an_accepted_candidate_points_at_it() {
    let m = apply(verb_model(gerundio_table()), Message::ConfirmEntry);
    let m = apply(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::NextSuggestion);
    let m = apply(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::PreviousConjugacao);
    let state = conjugation_state(&m);
    assert_eq!(state.translation.value(), "reclamendo");
    assert_eq!(state.word_index, 1);
    assert_eq!(state.word_candidates.len(), 3);
}

#[test]
fn a_typed_word_with_spaces_does_not_conflict_with_its_own_mapping() {
    let mut m = verb_model(two_slot_table());
    m.dictionary.insert("-RS", "reclamação");
    let m = type_text(at_substantivacao(m), " reclamação ");
    assert!(m.conflicts.is_empty(), "conflicts = {:?}", m.conflicts);
}

#[test]
fn search_filters_in_the_models_steno_form() {
    let model = Model {
        dictionary: Dictionary::from_pairs([("KEU", "que"), ("KAT", "gato")]),
        steno_form: StenoForm::Reduced,
        ..Model::default()
    };
    let model = apply(model, Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('K')));
    let model = apply(model, Message::EditInput(EditOp::Insert('I')));

    assert_eq!(searching_state(&model).results, vec![0]);
}

fn toggle_model() -> Model {
    Model {
        dictionary: Dictionary::from_pairs([("KEU", "que"), ("KAT", "gato")]),
        ..Model::default()
    }
}

#[test]
fn toggle_switches_the_steno_form_in_search() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Reduced);
    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Canonical);
}

#[test]
fn toggling_recomputes_the_results_for_the_current_query() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('K')));
    let model = apply(model, Message::EditInput(EditOp::Insert('I')));
    assert!(searching_state(&model).results.is_empty());

    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(searching_state(&model).results, vec![0]);
}

#[test]
fn toggling_scrolls_back_to_the_top() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn steno_form_survives_leaving_and_reentering_search() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ToggleStenoForm);
    let model = apply(model, Message::Cancel);
    let model = apply(model, Message::StartSearch);
    assert_eq!(model.steno_form, StenoForm::Reduced);
}

#[test]
fn toggling_outside_search_changes_nothing() {
    let model = apply(toggle_model(), Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Canonical);
    assert_eq!(model.flow, AppFlow::Browsing);
}

#[test]
fn toggling_never_touches_the_dictionary_or_emits_effects() {
    let model = apply(toggle_model(), Message::StartSearch);
    let (model, effect) = update(model, Message::ToggleStenoForm);
    assert!(effect.is_none());
    assert_eq!(model.dictionary.entries()[0].steno, "KEU");
}
