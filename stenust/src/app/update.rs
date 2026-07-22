use crate::app::effect::Effect;
use crate::app::message::Message;
use crate::app::model::{AddEntryState, AddField, AppFlow, Model, RunningState, SearchState};
use crate::app::text_input::TextInput;
use crate::domain::conflict::detect_conflict;
use crate::domain::entry::{Entry, WordCategory};
use crate::domain::search::search;

pub const MENU_LEN: usize = 3;
pub const ADD_MENU_LEN: usize = 4;
pub const REVIEW_MENU_LEN: usize = 3;
pub const PAGE_STEP: usize = 10;

pub fn update(mut model: Model, message: Message) -> (Model, Option<Effect>) {
    let mut effect = None;
    match message {
        Message::Quit => model.running_state = RunningState::Done,
        Message::MenuUp => {
            if let AppFlow::AddMenu { selection } = &mut model.flow {
                *selection = (*selection + ADD_MENU_LEN - 1) % ADD_MENU_LEN;
            } else if let AppFlow::ReviewingBatch { selection, .. } = &mut model.flow {
                *selection = (*selection + REVIEW_MENU_LEN - 1) % REVIEW_MENU_LEN;
            } else if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + MENU_LEN - 1) % MENU_LEN;
            }
        }
        Message::MenuDown => {
            if let AppFlow::AddMenu { selection } = &mut model.flow {
                *selection = (*selection + 1) % ADD_MENU_LEN;
            } else if let AppFlow::ReviewingBatch { selection, .. } = &mut model.flow {
                *selection = (*selection + 1) % REVIEW_MENU_LEN;
            } else if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + 1) % MENU_LEN;
            }
        }
        Message::MenuActivate => {
            if model.flow == AppFlow::Browsing {
                match model.menu_selection {
                    0 => model.flow = AppFlow::AddMenu { selection: 0 },
                    1 => {
                        model.flow = AppFlow::Searching(SearchState::default());
                        recompute_search(&mut model, true);
                    }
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
            } else {
                let review = match &model.flow {
                    AppFlow::ReviewingBatch {
                        selection,
                        category,
                    } => Some((*selection, category.clone())),
                    _ => None,
                };
                if let Some((selection, category)) = review {
                    match selection {
                        0 => {
                            for entry in std::mem::take(&mut model.pending) {
                                model.dictionary.insert(entry.steno, entry.translation);
                            }
                            model.flow = AppFlow::AddMenu { selection: 0 };
                            effect = Some(Effect::SaveDictionary);
                        }
                        1 => {
                            let staged = model.pending.pop();
                            let mut state = AddEntryState {
                                category,
                                ..Default::default()
                            };
                            if let Some(entry) = staged {
                                state.steno = TextInput::new(entry.steno);
                                state.translation = TextInput::new(entry.translation);
                            }
                            model.flow = AppFlow::AddingEntry(state);
                        }
                        2 => {
                            model.pending.clear();
                            model.flow = AppFlow::AddMenu { selection: 0 };
                        }
                        _ => {}
                    }
                }
            }
        }
        Message::StartAddEntry => model.flow = AppFlow::AddMenu { selection: 0 },
        Message::StartSearch => {
            model.flow = AppFlow::Searching(SearchState::default());
            recompute_search(&mut model, true);
        }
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
            let previous_query = match &model.flow {
                AppFlow::Searching(state) => Some(state.query.value().to_string()),
                _ => None,
            };
            match &mut model.flow {
                AppFlow::AddingEntry(state) => match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                },
                AppFlow::Searching(state) => state.query.apply(op),
                _ => {}
            }
            recompute_conflicts(&mut model);
            let query_changed = match &model.flow {
                AppFlow::Searching(state) => previous_query.as_deref() != Some(state.query.value()),
                _ => true,
            };
            recompute_search(&mut model, query_changed);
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
            let staged = if let AppFlow::AddingEntry(ref state) = model.flow {
                Some((
                    state.steno.value().to_string(),
                    state.translation.value().to_string(),
                    state.category.clone(),
                ))
            } else {
                None
            };
            if let Some((steno, translation, category)) = staged {
                let incomplete = steno.trim().is_empty() || translation.trim().is_empty();
                if !incomplete {
                    match detect_conflict(&model.dictionary, &steno, &translation) {
                        Some(conflict) => model.conflicts = vec![conflict],
                        None => {
                            model.conflicts.clear();
                            model.pending.push(Entry::new(steno, translation));
                            model.flow = AppFlow::ReviewingBatch {
                                selection: 0,
                                category,
                            };
                        }
                    }
                }
            }
        }
        Message::ScrollUp => scroll_by(&mut model, -1),
        Message::ScrollDown => scroll_by(&mut model, 1),
        Message::ScrollPageUp => scroll_by(&mut model, -(PAGE_STEP as isize)),
        Message::ScrollPageDown => scroll_by(&mut model, PAGE_STEP as isize),
        Message::Cancel => {
            model.conflicts.clear();
            if matches!(model.flow, AppFlow::ReviewingBatch { .. }) {
                model.pending.clear();
            }
            model.flow = match model.flow {
                AppFlow::AddingEntry(_) | AppFlow::ReviewingBatch { .. } => {
                    AppFlow::AddMenu { selection: 0 }
                }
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

fn recompute_search(model: &mut Model, reset_scroll: bool) {
    let results = match &model.flow {
        AppFlow::Searching(state) => search(&model.dictionary, state.query.value()),
        _ => return,
    };
    if let AppFlow::Searching(state) = &mut model.flow {
        state.results = results;
        if reset_scroll {
            state.scroll = 0;
        }
    }
}

fn scroll_by(model: &mut Model, delta: isize) {
    if let AppFlow::Searching(state) = &mut model.flow {
        let last = state.results.len().saturating_sub(1) as isize;
        state.scroll = (state.scroll as isize + delta).clamp(0, last) as usize;
    }
}
