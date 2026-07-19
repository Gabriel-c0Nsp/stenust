use crate::app::effect::Effect;
use crate::app::message::Message;
use crate::app::model::{AddEntryState, AddField, AppFlow, Model, RunningState};
use crate::app::text_input::TextInput;
use crate::domain::conflict::detect_conflict;
use crate::domain::entry::WordCategory;

pub const MENU_LEN: usize = 3;
pub const ADD_MENU_LEN: usize = 4;

pub fn update(mut model: Model, message: Message) -> (Model, Option<Effect>) {
    let mut effect = None;
    match message {
        Message::Quit => model.running_state = RunningState::Done,
        Message::MenuUp => {
            if let AppFlow::AddMenu { selection } = &mut model.flow {
                *selection = (*selection + ADD_MENU_LEN - 1) % ADD_MENU_LEN;
            } else if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + MENU_LEN - 1) % MENU_LEN;
            }
        }
        Message::MenuDown => {
            if let AppFlow::AddMenu { selection } = &mut model.flow {
                *selection = (*selection + 1) % ADD_MENU_LEN;
            } else if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + 1) % MENU_LEN;
            }
        }
        Message::MenuActivate => {
            if model.flow == AppFlow::Browsing {
                match model.menu_selection {
                    0 => model.flow = AppFlow::AddMenu { selection: 0 },
                    1 => model.flow = AppFlow::Searching,
                    2 => model.running_state = RunningState::Done,
                    _ => {}
                }
            } else if let AppFlow::AddMenu { selection } = model.flow {
                match selection {
                    0 => {
                        model.flow = AppFlow::AddingEntry(AddEntryState {
                            category: Some(WordCategory::Verb),
                            ..Default::default()
                        })
                    }
                    1 => {
                        model.flow = AppFlow::AddingEntry(AddEntryState {
                            category: Some(WordCategory::Noun),
                            ..Default::default()
                        })
                    }
                    2 => model.flow = AppFlow::Browsing,
                    3 => model.running_state = RunningState::Done,
                    _ => {}
                }
            }
        }
        Message::StartAddEntry => model.flow = AppFlow::AddMenu { selection: 0 },
        Message::StartSearch => model.flow = AppFlow::Searching,
        Message::InputSteno(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.steno = TextInput::new(value);
            }
            recompute_conflicts(&mut model);
        }
        Message::InputTranslation(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.translation = TextInput::new(value);
            }
            recompute_conflicts(&mut model);
        }
        Message::SelectCategory(category) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.category = Some(category);
            }
        }
        Message::EditInput(op) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                }
            }
            recompute_conflicts(&mut model);
        }
        Message::ToggleField => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.focused = match state.focused {
                    AddField::Steno => AddField::Translation,
                    AddField::Translation => AddField::Steno,
                };
            }
        }
        Message::AdvanceFlexao | Message::SkipFlexao => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.flexao_index += 1;
            }
        }
        Message::ConfirmEntry => {
            let pair = if let AppFlow::AddingEntry(ref state) = model.flow {
                Some((
                    state.steno.value().to_string(),
                    state.translation.value().to_string(),
                ))
            } else {
                None
            };
            if let Some((steno, translation)) = pair {
                if steno.trim().is_empty() || translation.trim().is_empty() {
                    model.conflicts.clear();
                } else {
                    match detect_conflict(&model.dictionary, &steno, &translation) {
                        Some(conflict) => model.conflicts = vec![conflict],
                        None => {
                            model.conflicts.clear();
                            model.dictionary.insert(steno, translation);
                            model.flow = AppFlow::AddMenu { selection: 0 };
                            effect = Some(Effect::SaveDictionary);
                        }
                    }
                }
            }
        }
        Message::UpdateSearchQuery(query) => model.search_query = query,
        Message::Cancel => {
            model.conflicts.clear();
            model.flow = match model.flow {
                AppFlow::AddingEntry(_) => AppFlow::AddMenu { selection: 0 },
                _ => AppFlow::Browsing,
            };
        }
    }
    (model, effect)
}

fn recompute_conflicts(model: &mut Model) {
    if let AppFlow::AddingEntry(ref state) = model.flow {
        model.conflicts = detect_conflict(
            &model.dictionary,
            state.steno.value(),
            state.translation.value(),
        )
        .into_iter()
        .collect();
    }
}
