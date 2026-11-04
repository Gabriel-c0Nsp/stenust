use crate::app::effect::Effect;
use crate::app::message::Message;
use crate::app::model::{
    AddEntryState, AddField, AppFlow, ConjugationState, FeminineState, Model, PluralState,
    RunningState, SearchState, VerbStep,
};
use crate::app::text_input::TextInput;
use crate::domain::conflict::{detect_conflict, detect_conflict_in};
use crate::domain::conjugation::conjugate;
use crate::domain::entry::{Entry, WordCategory};
use crate::domain::feminize::{feminize_steno, feminize_word};
use crate::domain::pluralize::{pluralize_steno, pluralize_word};
use crate::domain::search::search;
use crate::domain::steno::{add_final_s, strip_whitespace};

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
                verb_raiz,
                ..
            } = &model.flow
            {
                let selection = *selection;
                let category = category.clone();
                let verb_raiz = verb_raiz.clone();
                effect = activate_review(&mut model, selection, category, verb_raiz);
            }
        }
        Message::StartAddEntry => model.flow = AppFlow::AddMenu { selection: 0 },
        Message::StartSearch => {
            model.flow = AppFlow::Searching(SearchState::default());
            recompute_search(&mut model, true);
        }
        Message::ToggleStenoForm => {
            if matches!(model.flow, AppFlow::Searching(_)) {
                model.steno_form = model.steno_form.toggled();
                recompute_search(&mut model, true);
            }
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
                AppFlow::SuggestingFeminine(state) => match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                },
                AppFlow::ConjugatingVerb(state) => match state.focused {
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
            AppFlow::SuggestingFeminine(state) => {
                state.focused = match state.focused {
                    AddField::Steno => AddField::Translation,
                    AddField::Translation => AddField::Steno,
                }
            }
            AppFlow::ConjugatingVerb(state) => {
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
                    state.base.clone(),
                    state.next_singular.clone(),
                )),
                _ => None,
            };
            if let Some((steno, translation, category, base, next_singular)) = staged {
                let steno = strip_whitespace(&steno);
                let incomplete = steno.trim().is_empty() || translation.trim().is_empty();
                let clashes =
                    detect_conflict_in(&model.dictionary, &model.pending, &steno, &translation);
                match clashes {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None if !incomplete => {
                        model.conflicts.clear();
                        model.pending.push(Entry::new(steno, translation));
                        match next_singular {
                            Some((ns_steno, ns_word)) => {
                                model.flow = AppFlow::SuggestingPlural(plural_state(
                                    &ns_steno, &ns_word, category, base, None,
                                ));
                                recompute_conflicts(&mut model);
                            }
                            None => {
                                model.flow = AppFlow::ReviewingBatch {
                                    selection: 0,
                                    category,
                                    scroll: 0,
                                    verb_raiz: None,
                                };
                            }
                        }
                    }
                    None => {}
                }
            }
        }
        Message::SkipFlexao => {
            let next = match &model.flow {
                AppFlow::SuggestingPlural(state) => Some((
                    state.category.clone(),
                    state.base.clone(),
                    state.next_singular.clone(),
                )),
                _ => None,
            };
            if let Some((category, base, next_singular)) = next {
                model.conflicts.clear();
                match next_singular {
                    Some((ns_steno, ns_word)) => {
                        model.flow = AppFlow::SuggestingPlural(plural_state(
                            &ns_steno, &ns_word, category, base, None,
                        ));
                        recompute_conflicts(&mut model);
                    }
                    None => {
                        model.flow = AppFlow::ReviewingBatch {
                            selection: 0,
                            category,
                            scroll: 0,
                            verb_raiz: None,
                        };
                    }
                }
            }
        }
        Message::PreviousFlexao => {
            let base = match &model.flow {
                AppFlow::SuggestingPlural(state) => {
                    Some((state.category.clone(), state.base.clone()))
                }
                _ => None,
            };
            if let Some((category, (base_steno, base_word))) = base {
                model.pending.clear();
                model.conflicts.clear();
                model.flow = AppFlow::AddingEntry(AddEntryState {
                    steno: TextInput::new(base_steno),
                    translation: TextInput::new(base_word),
                    category,
                    ..Default::default()
                });
                recompute_conflicts(&mut model);
            }
        }
        Message::AdvanceFeminino => {
            let resolved = if let AppFlow::SuggestingFeminine(state) = &model.flow {
                let steno = state.steno.value().to_string();
                let steno = strip_whitespace(&steno);
                let translation = state.translation.value().to_string();
                let incomplete = steno.trim().is_empty() || translation.trim().is_empty();
                let clash =
                    detect_conflict_in(&model.dictionary, &model.pending, &steno, &translation);
                Some((clash, incomplete, steno, translation, state.base.clone()))
            } else {
                None
            };
            if let Some((clash, incomplete, steno, translation, base)) = resolved {
                match clash {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None if incomplete => {}
                    None => {
                        model.conflicts.clear();
                        model
                            .pending
                            .push(Entry::new(steno.clone(), translation.clone()));
                        model.flow = AppFlow::SuggestingPlural(plural_state(
                            &base.0,
                            &base.1,
                            Some(WordCategory::Noun),
                            base.clone(),
                            Some((steno, translation)),
                        ));
                        recompute_conflicts(&mut model);
                    }
                }
            }
        }
        Message::SkipFeminino => {
            let base = match &model.flow {
                AppFlow::SuggestingFeminine(state) => Some(state.base.clone()),
                _ => None,
            };
            if let Some(base) = base {
                model.conflicts.clear();
                model.flow = AppFlow::SuggestingPlural(plural_state(
                    &base.0,
                    &base.1,
                    Some(WordCategory::Noun),
                    base.clone(),
                    None,
                ));
                recompute_conflicts(&mut model);
            }
        }
        Message::PreviousFeminino => {
            let base = match &model.flow {
                AppFlow::SuggestingFeminine(state) => Some(state.base.clone()),
                _ => None,
            };
            if let Some((base_steno, base_word)) = base {
                model.pending.clear();
                model.conflicts.clear();
                model.flow = AppFlow::AddingEntry(AddEntryState {
                    steno: TextInput::new(base_steno),
                    translation: TextInput::new(base_word),
                    category: Some(WordCategory::Noun),
                    ..Default::default()
                });
                recompute_conflicts(&mut model);
            }
        }
        Message::AdvanceConjugacao => {
            let resolved = if let AppFlow::ConjugatingVerb(state) = &model.flow {
                let (steno, translation) = typed_entry(state);
                let incomplete = steno.is_empty() || translation.is_empty();
                let haystack: Vec<Entry> = state.decided.iter().flatten().cloned().collect();
                let clash = detect_conflict_in(&model.dictionary, &haystack, &steno, &translation);
                Some((clash, incomplete, steno, translation))
            } else {
                None
            };
            if let Some((clash, incomplete, steno, translation)) = resolved {
                match clash {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None if incomplete => {}
                    None => advance_conjugation(&mut model, Some(Entry::new(steno, translation))),
                }
            }
        }
        Message::SkipConjugacao => {
            if matches!(model.flow, AppFlow::ConjugatingVerb(_)) {
                advance_conjugation(&mut model, None);
            }
        }
        Message::PreviousConjugacao => {
            if let AppFlow::ConjugatingVerb(state) = &mut model.flow
                && state.index > 0
            {
                state.index -= 1;
                let restored = state.decided.pop().flatten();
                load_step(state);
                if let Some(entry) = restored {
                    restore_decision(state, entry);
                }
            }
            model.conflicts.clear();
            recompute_conflicts(&mut model);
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
                let steno = strip_whitespace(&steno);
                let incomplete = steno.trim().is_empty() || translation.trim().is_empty();
                if !incomplete {
                    match detect_conflict(&model.dictionary, &steno, &translation) {
                        Some(conflict) => model.conflicts = vec![conflict],
                        None => {
                            model.conflicts.clear();
                            if category == Some(WordCategory::Verb) {
                                start_conjugation(&mut model, &steno, &translation);
                            } else {
                                model
                                    .pending
                                    .push(Entry::new(steno.clone(), translation.clone()));
                                match feminize_word(&translation) {
                                    Some(feminine_word) => {
                                        model.flow = AppFlow::SuggestingFeminine(FeminineState {
                                            steno: TextInput::new(feminize_steno(&steno)),
                                            translation: TextInput::new(feminine_word),
                                            focused: AddField::default(),
                                            base: (steno.clone(), translation.clone()),
                                        });
                                    }
                                    None => {
                                        model.flow = AppFlow::SuggestingPlural(plural_state(
                                            &steno,
                                            &translation,
                                            category,
                                            (steno.clone(), translation.clone()),
                                            None,
                                        ));
                                    }
                                }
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
                AppFlow::ReviewingBatch { .. }
                    | AppFlow::SuggestingPlural(_)
                    | AppFlow::ConjugatingVerb(_)
                    | AppFlow::SuggestingFeminine(_)
            ) {
                model.pending.clear();
            }
            model.flow = match model.flow {
                AppFlow::AddingEntry(_)
                | AppFlow::ReviewingBatch { .. }
                | AppFlow::SuggestingPlural(_)
                | AppFlow::ConjugatingVerb(_)
                | AppFlow::SuggestingFeminine(_) => AppFlow::AddMenu { selection: 0 },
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
    verb_raiz: Option<(String, String)>,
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
            if category == Some(WordCategory::Verb) {
                model.pending.clear();
                model.flow = match verb_raiz {
                    Some((word, steno)) => {
                        let flexoes = conjugate(&model.conjugation, &word, &steno);
                        if flexoes.is_empty() {
                            AppFlow::AddingEntry(AddEntryState {
                                steno: TextInput::new(steno),
                                translation: TextInput::new(word),
                                category,
                                ..Default::default()
                            })
                        } else {
                            let mut state = ConjugationState {
                                flexoes,
                                raiz_word: word,
                                raiz_steno: steno,
                                ..Default::default()
                            };
                            load_step(&mut state);
                            AppFlow::ConjugatingVerb(state)
                        }
                    }
                    None => AppFlow::AddingEntry(AddEntryState {
                        category,
                        ..Default::default()
                    }),
                };
                recompute_conflicts(model);
                return None;
            }
            let base = model.pending.first().cloned();
            model.pending.clear();
            model.flow = match base {
                Some(entry) => AppFlow::AddingEntry(AddEntryState {
                    steno: TextInput::new(entry.steno),
                    translation: TextInput::new(entry.translation),
                    category,
                    ..Default::default()
                }),
                None => AppFlow::AddingEntry(AddEntryState {
                    category,
                    ..Default::default()
                }),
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
    let found = match &model.flow {
        AppFlow::AddingEntry(state) => detect_conflict(
            &model.dictionary,
            state.steno.value(),
            state.translation.value(),
        ),
        AppFlow::SuggestingPlural(state) => detect_conflict_in(
            &model.dictionary,
            &model.pending,
            state.steno.value(),
            state.translation.value(),
        ),
        AppFlow::SuggestingFeminine(state) => detect_conflict_in(
            &model.dictionary,
            &model.pending,
            state.steno.value(),
            state.translation.value(),
        ),
        AppFlow::ConjugatingVerb(state) => {
            let haystack: Vec<Entry> = state.decided.iter().flatten().cloned().collect();
            let (steno, translation) = typed_entry(state);
            detect_conflict_in(&model.dictionary, &haystack, &steno, &translation)
        }
        _ => return,
    };
    model.conflicts = found.into_iter().collect();
}

fn recompute_search(model: &mut Model, reset_scroll: bool) {
    let results = match &model.flow {
        AppFlow::Searching(state) => {
            search(&model.dictionary, state.query.value(), model.steno_form)
        }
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
    let pending_last = model.pending.len().saturating_sub(1) as isize;
    match &mut model.flow {
        AppFlow::Searching(state) => {
            let last = state.results.len().saturating_sub(1) as isize;
            state.scroll = (state.scroll as isize + delta).clamp(0, last) as usize;
        }
        AppFlow::ReviewingBatch { scroll, .. } => {
            *scroll = (*scroll as isize + delta).clamp(0, pending_last) as usize;
        }
        _ => {}
    }
}

fn load_step(state: &mut ConjugationState) {
    let Some((steno, words, focus_word)) = step_suggestion(state) else {
        return;
    };
    state.steno = TextInput::new(steno);
    state.translation = TextInput::new(words.first().cloned().unwrap_or_default());
    state.word_index = 0;
    if focus_word || words.len() > 1 {
        state.focused = AddField::Translation;
    }
    state.word_candidates = words;
}

fn typed_entry(state: &ConjugationState) -> (String, String) {
    (
        strip_whitespace(state.steno.value()),
        state.translation.value().trim().to_string(),
    )
}

fn restore_decision(state: &mut ConjugationState, entry: Entry) {
    state.word_index = state
        .word_candidates
        .iter()
        .position(|word| *word == entry.translation)
        .unwrap_or(0);
    state.steno = TextInput::new(entry.steno);
    state.translation = TextInput::new(entry.translation);
}

fn step_suggestion(state: &ConjugationState) -> Option<(String, Vec<String>, bool)> {
    match state.current_step()? {
        VerbStep::Flexao(flexao) => Some((flexao.steno.clone(), flexao.words.clone(), false)),
        VerbStep::Substantivacao => Some((add_final_s(&state.raiz_steno), Vec::new(), true)),
        VerbStep::PluralSubstantivacao => {
            let accepted = state.decided.last()?.as_ref()?;
            let steno = pluralize_steno(&accepted.steno).into_iter().next()?;
            Some((steno, pluralize_word(&accepted.translation), true))
        }
    }
}

fn start_conjugation(model: &mut Model, raiz_steno: &str, raiz_word: &str) {
    let flexoes = conjugate(&model.conjugation, raiz_word, raiz_steno);
    if flexoes.is_empty() {
        model.flow = AppFlow::AddMenu { selection: 0 };
        return;
    }
    let mut state = ConjugationState {
        flexoes,
        raiz_word: raiz_word.to_string(),
        raiz_steno: raiz_steno.to_string(),
        ..Default::default()
    };
    load_step(&mut state);
    model.flow = AppFlow::ConjugatingVerb(state);
    recompute_conflicts(model);
}

fn advance_conjugation(model: &mut Model, decision: Option<Entry>) {
    let finished = if let AppFlow::ConjugatingVerb(state) = &mut model.flow {
        let skipped_substantivacao =
            decision.is_none() && matches!(state.current_step(), Some(VerbStep::Substantivacao));
        state.decided.push(decision);
        state.index += 1;
        if state.index >= state.total_steps() || skipped_substantivacao {
            true
        } else {
            load_step(state);
            false
        }
    } else {
        return;
    };
    model.conflicts.clear();
    if finished {
        let (decided, raiz) = match &model.flow {
            AppFlow::ConjugatingVerb(state) => (
                state.decided.clone(),
                Some((state.raiz_word.clone(), state.raiz_steno.clone())),
            ),
            _ => (Vec::new(), None),
        };
        for entry in decided.into_iter().flatten() {
            model.pending.push(entry);
        }
        model.flow = AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Verb),
            scroll: 0,
            verb_raiz: raiz,
        };
    } else {
        recompute_conflicts(model);
    }
}

fn plural_state(
    steno: &str,
    translation: &str,
    category: Option<WordCategory>,
    base: (String, String),
    next_singular: Option<(String, String)>,
) -> PluralState {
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
        base,
        next_singular,
    }
}

fn move_suggestion(model: &mut Model, delta: isize) {
    match &mut model.flow {
        AppFlow::SuggestingPlural(state) => match state.focused {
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
        },
        AppFlow::ConjugatingVerb(state) => {
            let len = state.word_candidates.len();
            if state.focused != AddField::Translation || len < 2 {
                return;
            }
            state.word_index =
                ((state.word_index as isize + delta).rem_euclid(len as isize)) as usize;
            state.translation = TextInput::new(state.word_candidates[state.word_index].clone());
        }
        _ => {}
    }
    recompute_conflicts(model);
}
