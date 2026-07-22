use crate::app::effect::Effect;
use crate::app::message::Message;
use crate::app::model::{
    AddEntryState, AddField, AppFlow, Model, PluralState, RunningState, SearchState,
};
use crate::app::text_input::TextInput;
use crate::domain::conflict::{detect_conflict, detect_conflict_in};
use crate::domain::entry::{Entry, WordCategory};
use crate::domain::pluralize::{pluralize_steno, pluralize_word};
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
            } else if let AppFlow::ReviewingBatch {
                selection,
                category,
            } = &model.flow
            {
                let selection = *selection;
                let category = category.clone();
                effect = activate_review(&mut model, selection, category);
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
                AppFlow::SuggestingPlural(state) => match state.focused {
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
        Message::ToggleField => match &mut model.flow {
            AppFlow::AddingEntry(state) => {
                state.focused = match state.focused {
                    AddField::Steno => AddField::Translation,
                    AddField::Translation => AddField::Steno,
                }
            }
            AppFlow::SuggestingPlural(state) => {
                state.focused = match state.focused {
                    AddField::Steno => AddField::Translation,
                    AddField::Translation => AddField::Steno,
                }
            }
            _ => {}
        },
        Message::AdvanceFlexao => {
            let staged = match &model.flow {
                AppFlow::SuggestingPlural(state) => Some((
                    state.steno.value().to_string(),
                    state.translation.value().to_string(),
                    state.category.clone(),
                )),
                _ => None,
            };
            if let Some((steno, translation, category)) = staged {
                let incomplete = steno.trim().is_empty() || translation.trim().is_empty();
                let clashes =
                    detect_conflict_in(&model.dictionary, &model.pending, &steno, &translation);
                match clashes {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None if !incomplete => {
                        model.conflicts.clear();
                        model.pending.push(Entry::new(steno, translation));
                        model.flow = AppFlow::ReviewingBatch {
                            selection: 0,
                            category,
                        };
                    }
                    None => {}
                }
            }
        }
        Message::SkipFlexao => {
            if let AppFlow::SuggestingPlural(state) = &model.flow {
                let category = state.category.clone();
                model.conflicts.clear();
                model.flow = AppFlow::ReviewingBatch {
                    selection: 0,
                    category,
                };
            }
        }
        Message::PreviousFlexao => {
            if let AppFlow::SuggestingPlural(state) = &model.flow {
                let category = state.category.clone();
                let staged = model.pending.pop();
                let mut editor = AddEntryState {
                    category,
                    ..Default::default()
                };
                if let Some(entry) = staged {
                    editor.steno = TextInput::new(entry.steno);
                    editor.translation = TextInput::new(entry.translation);
                }
                model.conflicts.clear();
                model.flow = AppFlow::AddingEntry(editor);
                recompute_conflicts(&mut model);
            }
        }
        Message::NextSuggestion => move_suggestion(&mut model, 1),
        Message::PreviousSuggestion => move_suggestion(&mut model, -1),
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
                            model
                                .pending
                                .push(Entry::new(steno.clone(), translation.clone()));
                            let is_verb = category == Some(WordCategory::Verb);
                            model.flow = if is_verb {
                                AppFlow::ReviewingBatch {
                                    selection: 0,
                                    category,
                                }
                            } else {
                                AppFlow::SuggestingPlural(plural_state(
                                    &steno,
                                    &translation,
                                    category,
                                ))
                            };
                            if !is_verb {
                                recompute_conflicts(&mut model);
                            }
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
            if matches!(
                model.flow,
                AppFlow::ReviewingBatch { .. } | AppFlow::SuggestingPlural(_)
            ) {
                model.pending.clear();
            }
            model.flow = match model.flow {
                AppFlow::AddingEntry(_)
                | AppFlow::ReviewingBatch { .. }
                | AppFlow::SuggestingPlural(_) => AppFlow::AddMenu { selection: 0 },
                _ => AppFlow::Browsing,
            };
        }
    }
    (model, effect)
}

fn activate_review(
    model: &mut Model,
    selection: usize,
    category: Option<WordCategory>,
) -> Option<Effect> {
    match selection {
        0 => {
            for entry in std::mem::take(&mut model.pending) {
                model.dictionary.insert(entry.steno, entry.translation);
            }
            model.flow = AppFlow::AddMenu { selection: 0 };
            Some(Effect::SaveDictionary)
        }
        1 => {
            let staged = model.pending.pop();
            model.flow = match staged {
                None => AppFlow::AddingEntry(AddEntryState {
                    category,
                    ..Default::default()
                }),
                Some(entry) => {
                    if model.pending.is_empty() {
                        AppFlow::AddingEntry(AddEntryState {
                            steno: TextInput::new(entry.steno),
                            translation: TextInput::new(entry.translation),
                            category,
                            ..Default::default()
                        })
                    } else {
                        let base = model.pending[0].clone();
                        let mut state = plural_state(&base.steno, &base.translation, category);
                        state.steno = TextInput::new(entry.steno);
                        state.translation = TextInput::new(entry.translation);
                        AppFlow::SuggestingPlural(state)
                    }
                }
            };
            recompute_conflicts(model);
            None
        }
        2 => {
            model.pending.clear();
            model.flow = AppFlow::AddMenu { selection: 0 };
            None
        }
        _ => None,
    }
}

fn recompute_conflicts(model: &mut Model) {
    let candidate = match &model.flow {
        AppFlow::AddingEntry(state) => Some((
            state.steno.value().to_string(),
            state.translation.value().to_string(),
            false,
        )),
        AppFlow::SuggestingPlural(state) => Some((
            state.steno.value().to_string(),
            state.translation.value().to_string(),
            true,
        )),
        _ => return,
    };
    if let Some((steno, translation, against_batch)) = candidate {
        let found = if against_batch {
            detect_conflict_in(&model.dictionary, &model.pending, &steno, &translation)
        } else {
            detect_conflict(&model.dictionary, &steno, &translation)
        };
        model.conflicts = found.into_iter().collect();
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

fn plural_state(steno: &str, translation: &str, category: Option<WordCategory>) -> PluralState {
    let steno_candidates = pluralize_steno(steno);
    let word_candidates = pluralize_word(translation);
    PluralState {
        steno: TextInput::new(steno_candidates.first().cloned().unwrap_or_default()),
        translation: TextInput::new(word_candidates.first().cloned().unwrap_or_default()),
        steno_candidates,
        word_candidates,
        steno_index: 0,
        word_index: 0,
        focused: AddField::default(),
        category,
    }
}

fn move_suggestion(model: &mut Model, delta: isize) {
    if let AppFlow::SuggestingPlural(state) = &mut model.flow {
        match state.focused {
            AddField::Steno => {
                let len = state.steno_candidates.len();
                if len == 0 {
                    return;
                }
                state.steno_index =
                    ((state.steno_index as isize + delta).rem_euclid(len as isize)) as usize;
                state.steno = TextInput::new(state.steno_candidates[state.steno_index].clone());
            }
            AddField::Translation => {
                let len = state.word_candidates.len();
                if len == 0 {
                    return;
                }
                state.word_index =
                    ((state.word_index as isize + delta).rem_euclid(len as isize)) as usize;
                state.translation = TextInput::new(state.word_candidates[state.word_index].clone());
            }
        }
    }
    recompute_conflicts(model);
}
