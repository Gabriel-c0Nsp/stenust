# Feminino de Substantivo Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Depois da entrada base de um substantivo, oferecer a forma feminina (pulavel) e, se aceita, tambem a forma feminina pluralizada.

**Architecture:** Fluxo `base -> feminino -> plural do base -> plural do feminino -> revisao`. Passo feminino = nova variante `AppFlow::SuggestingFeminine` de campo unico (espelha o esteira do verbo). Os dois passos de plural reusam `SuggestingPlural`, que ganha um `next_singular: Option<(String,String)>` para encadear a segunda passada. Feminizacao vive em `domain::feminize` (funcoes puras).

**Tech Stack:** Rust 2024, Ratatui 0.30, The Elm Architecture como FSM (`update` reducer puro, `view` imutavel, `map_key` puro).

## Global Constraints

- **Sem em dashes** em codigo ou comentario. Use hifen, virgula, ou reescreva.
- **Evite comentarios.** Nomes claros, uma responsabilidade por funcao.
- **Strings de UI em portugues com acento.** Caminhos/TOML sem acento.
- **Cortar sufixo por caractere, nunca por byte** (multibyte).
- **`map_key` e `view` sao EXAUSTIVOS sobre `AppFlow`, sem `_ =>`.** Todo arm novo e explicito.
- **Invariante transacional:** so o item Salvar da revisao escreve no dicionario ou emite `Effect::SaveDictionary`. `pending` e a area de estagio.
- **Feminino e so de substantivo** (verbo ja tem feminino via `presente_ele`).
- **Conventional Commits** (cc-hook valida). Commits so do humano; **nunca** `Co-Authored-By: Claude`.
- Feminino do esteno = `add_asterisk` (star na posicao canonica do meio). Nunca concatenar string.

---

## Task 1: `domain::feminize` (funcoes puras)

**Files:**
- Create: `stenust/src/domain/feminize.rs`
- Modify: `stenust/src/domain/mod.rs`
- Test: `stenust/tests/feminization.rs`

**Interfaces:**
- Consumes: `crate::domain::steno::add_asterisk` (ja existe).
- Produces: `pub fn feminize_word(word: &str) -> Option<String>`; `pub fn feminize_steno(steno: &str) -> String`.

- [ ] **Step 1: Write the failing test**

Create `stenust/tests/feminization.rs`:

```rust
use stenust::domain::feminize::{feminize_steno, feminize_word};

#[test]
fn consonant_ending_appends_a() {
    assert_eq!(feminize_word("Doutor").as_deref(), Some("Doutora"));
    assert_eq!(feminize_word("professor").as_deref(), Some("professora"));
}

#[test]
fn o_ending_becomes_a() {
    assert_eq!(feminize_word("gato").as_deref(), Some("gata"));
    assert_eq!(feminize_word("menino").as_deref(), Some("menina"));
}

#[test]
fn a_ending_has_no_feminine() {
    assert_eq!(feminize_word("menina"), None);
    assert_eq!(feminize_word("Maria"), None);
}

#[test]
fn empty_word_has_no_feminine() {
    assert_eq!(feminize_word(""), None);
}

#[test]
fn feminine_steno_adds_the_asterisk() {
    assert_eq!(feminize_steno("-R"), "*R");
    assert_eq!(feminize_steno("SABG"), "SA*BG");
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --test feminization`
Expected: FAIL to compile (`domain::feminize` does not exist).

- [ ] **Step 3: Create the module**

Create `stenust/src/domain/feminize.rs`:

```rust
use crate::domain::steno::add_asterisk;

pub fn feminize_word(word: &str) -> Option<String> {
    let last = word.chars().last()?;
    match last.to_ascii_lowercase() {
        'a' => None,
        'o' => {
            let keep = word.chars().count().saturating_sub(1);
            let mut feminine: String = word.chars().take(keep).collect();
            feminine.push('a');
            Some(feminine)
        }
        _ => Some(format!("{word}a")),
    }
}

pub fn feminize_steno(steno: &str) -> String {
    add_asterisk(steno)
}
```

- [ ] **Step 4: Register the module**

In `stenust/src/domain/mod.rs`, add the line in alphabetical position (after `pub mod entry;`):

```rust
pub mod feminize;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --test feminization`
Expected: PASS (5 tests).

- [ ] **Step 6: Commit**

```bash
git add stenust/src/domain/feminize.rs stenust/src/domain/mod.rs stenust/tests/feminization.rs
git commit -m "feat(feminize): add noun feminization heuristic"
```

---

## Task 2: Plural encadeavel (`PluralState` + reducer de duas passadas)

Sem introduzir o passo feminino ainda. Da ao `SuggestingPlural` a capacidade de, ao terminar, abrir uma segunda passada de plural sobre outro singular (`next_singular`), e corrige o Voltar (`PreviousFlexao`) para o fluxo multi-passo.

**Files:**
- Modify: `stenust/src/app/model.rs` (`PluralState`)
- Modify: `stenust/src/app/update.rs` (`plural_state`, `AdvanceFlexao`, `SkipFlexao`, `PreviousFlexao`, ramo Noun de `ConfirmEntry`, ramo Noun de `activate_review`)
- Modify: `stenust/tests/ui_widgets.rs` (literal de `PluralState`)
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `pluralize_steno`, `pluralize_word` (ja existem).
- Produces: `PluralState.base: (String, String)`, `PluralState.next_singular: Option<(String, String)>`; nova assinatura `plural_state(steno, translation, category, base, next_singular)`.

- [ ] **Step 1: Add the fields to `PluralState`**

In `stenust/src/app/model.rs`, `PluralState` gains two fields (after `category`):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PluralState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub steno_candidates: Vec<String>,
    pub word_candidates: Vec<String>,
    pub steno_index: usize,
    pub word_index: usize,
    pub focused: AddField,
    pub category: Option<WordCategory>,
    pub base: (String, String),
    pub next_singular: Option<(String, String)>,
}
```

- [ ] **Step 2: Update `plural_state` and its call sites, then run to see the two new tests fail**

In `stenust/src/app/update.rs`, change `plural_state`:

```rust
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
```

In `ConfirmEntry`, the Noun branch call becomes (keep pushing the base first):

```rust
model
    .pending
    .push(Entry::new(steno.clone(), translation.clone()));
model.flow = AppFlow::SuggestingPlural(plural_state(
    &steno,
    &translation,
    category,
    (steno.clone(), translation.clone()),
    None,
));
recompute_conflicts(&mut model);
```

In `activate_review`, the non-verb `Some(entry)` else-branch call becomes:

```rust
let base = model.pending[0].clone();
let mut state = plural_state(
    &base.steno,
    &base.translation,
    category,
    (base.steno.clone(), base.translation.clone()),
    None,
);
state.steno = TextInput::new(entry.steno);
state.translation = TextInput::new(entry.translation);
AppFlow::SuggestingPlural(state)
```

In `stenust/tests/ui_widgets.rs`, the `plural_model()` literal (around line 1018) gains the two fields after `category: None,`:

```rust
            category: None,
            base: (String::new(), String::new()),
            next_singular: None,
```

Run: `cargo build` and confirm it compiles.

- [ ] **Step 3: Write the failing tests for the new behavior**

Add to `stenust/tests/tea_transitions.rs` (near the other plural tests):

```rust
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

    assert!(model.pending.is_empty(), "stepping back clears the whole batch");
    match model.flow {
        AppFlow::AddingEntry(state) => {
            assert_eq!(state.steno.value(), "KAT");
            assert_eq!(state.translation.value(), "gato");
            assert_eq!(state.category, Some(WordCategory::Noun));
        }
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}
```

Run: `cargo test --test tea_transitions accepting_a_plural_with_a_next_singular` (and the other two names). Expected: FAIL (current reducer ignores `next_singular` and `PreviousFlexao` still pops).

- [ ] **Step 4: Implement the two-pass reducer**

In `stenust/src/app/update.rs`, replace the `AdvanceFlexao`, `SkipFlexao`, and `PreviousFlexao` handlers:

```rust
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
        AppFlow::SuggestingPlural(state) => Some((state.category.clone(), state.base.clone())),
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
```

- [ ] **Step 5: Run the full suite**

Run: `cargo test`
Expected: PASS. The existing plural tests still pass (single-pass behavior unchanged: `next_singular` is `None`, and `PreviousFlexao` on a one-entry batch clears it and re-edits the base, same observable result). The three new tests pass.

- [ ] **Step 6: Lint, format, commit**

```bash
cargo clippy --all-targets && cargo fmt --check
git add stenust/src/app/model.rs stenust/src/app/update.rs stenust/tests/tea_transitions.rs stenust/tests/ui_widgets.rs
git commit -m "feat(plural): let the plural step chain to a second singular"
```

---

## Task 3: Passo feminino (variante, wiring, tela)

Insere o passo feminino antes do plural e liga tudo. Substantivo masculino agora vai para `SuggestingFeminine`; aceitar o feminino semeia o `next_singular` do plural.

**Files:**
- Modify: `stenust/src/app/model.rs` (`FeminineState`, variante `AppFlow::SuggestingFeminine`)
- Modify: `stenust/src/app/message.rs` (tres mensagens)
- Modify: `stenust/src/app/update.rs` (imports, ramo Noun de `ConfirmEntry`, tres handlers, `recompute_conflicts`, `EditInput`, `ToggleField`, `Cancel`)
- Modify: `stenust/src/app/input.rs` (`map_feminine_key`, arm de `map_key`)
- Modify: `stenust/src/ui/view.rs` (arm + import)
- Modify: `stenust/src/ui/screens/mod.rs` (modulo)
- Create: `stenust/src/ui/screens/feminine_step.rs`
- Test: `stenust/tests/tea_transitions.rs`, `stenust/tests/input_mapping.rs`, `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `feminize_word`, `feminize_steno` (Task 1); `plural_state(.., base, next_singular)` (Task 2).
- Produces: `AppFlow::SuggestingFeminine(FeminineState)`; `FeminineState { steno, translation, focused, base: (String, String) }`; messages `AdvanceFeminino`, `SkipFeminino`, `PreviousFeminino`.

- [ ] **Step 1: Add the state and the variant**

In `stenust/src/app/model.rs`, add the struct (near `PluralState`) and the variant (in `AppFlow`, after `SuggestingPlural`):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FeminineState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub focused: AddField,
    pub base: (String, String),
}
```

```rust
    SuggestingPlural(PluralState),
    SuggestingFeminine(FeminineState),
```

- [ ] **Step 2: Add the messages**

In `stenust/src/app/message.rs`, add after `PreviousFlexao`:

```rust
    AdvanceFeminino,
    SkipFeminino,
    PreviousFeminino,
```

- [ ] **Step 3: Write the failing transition tests**

Add to `stenust/tests/tea_transitions.rs`:

```rust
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
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);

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
fn accepting_the_feminine_stages_it_and_queues_its_plural() {
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);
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
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);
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
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);
    let model = apply(model, Message::AdvanceFeminino);
    let model = apply(model, Message::AdvanceFlexao);
    let model = apply(model, Message::AdvanceFlexao);

    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));
    let words: Vec<&str> = model.pending.iter().map(|e| e.translation.as_str()).collect();
    let base_plural = pluralize_word("Doutor")[0].clone();
    let fem_plural = pluralize_word("Doutora")[0].clone();
    assert_eq!(
        words,
        vec!["Doutor", "Doutora", base_plural.as_str(), fem_plural.as_str()]
    );
}

#[test]
fn stepping_back_from_the_feminine_clears_the_batch_and_re_edits_the_base() {
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);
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
    let model = apply(masculine_noun_editor("KTR", "Doutor"), Message::ConfirmEntry);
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
```

Run: `cargo build` first (expect compile errors: exhaustive `map_key`/`view` and the reducer do not handle `SuggestingFeminine` yet, and the messages are unhandled). This is expected before Steps 4-8.

- [ ] **Step 4: Wire `ConfirmEntry`, the three handlers, and the shared arms**

In `stenust/src/app/update.rs`, extend the imports:

```rust
use crate::app::model::{
    AddEntryState, AddField, AppFlow, ConjugationState, FeminineState, Model, PluralState,
    RunningState, SearchState,
};
```
```rust
use crate::domain::feminize::{feminize_steno, feminize_word};
```

Replace the Noun branch of `ConfirmEntry` (the `else` that builds `SuggestingPlural`) with the feminine fork:

```rust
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
```

Add the three handlers (near the plural handlers):

```rust
Message::AdvanceFeminino => {
    let resolved = if let AppFlow::SuggestingFeminine(state) = &model.flow {
        let steno = state.steno.value().to_string();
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
                model.pending.push(Entry::new(steno.clone(), translation.clone()));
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
```

Add the `SuggestingFeminine` arm to `recompute_conflicts` (same haystack as plural):

```rust
AppFlow::SuggestingFeminine(state) => detect_conflict_in(
    &model.dictionary,
    &model.pending,
    state.steno.value(),
    state.translation.value(),
),
```

Add the arm to the `EditInput` match:

```rust
AppFlow::SuggestingFeminine(state) => match state.focused {
    AddField::Steno => state.steno.apply(op),
    AddField::Translation => state.translation.apply(op),
},
```

Add the arm to the `ToggleField` match:

```rust
AppFlow::SuggestingFeminine(state) => {
    state.focused = match state.focused {
        AddField::Steno => AddField::Translation,
        AddField::Translation => AddField::Steno,
    }
}
```

In `Cancel`, add `SuggestingFeminine(_)` to both matches (the `matches!` that clears pending and the `match model.flow` that routes to `AddMenu`):

```rust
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
```

- [ ] **Step 5: Wire the input mapping**

In `stenust/src/app/input.rs`, add the `map_key` arm (keep the match exhaustive):

```rust
AppFlow::SuggestingFeminine(_) => map_feminine_key(key),
```

Add the function (mirrors `map_conjugation_key`):

```rust
fn map_feminine_key(key: KeyEvent) -> Option<Message> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipFeminino),
            KeyCode::Left => Some(Message::PreviousFeminino),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::AdvanceFeminino),
        KeyCode::Tab => Some(Message::ToggleField),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}
```

- [ ] **Step 6: Create the screen**

Create `stenust/src/ui/screens/feminine_step.rs`:

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

const LABEL: &str = "Sugestão (feminino):";
const HINT: &str = "Aceitar: <Enter>  Pular: Ctrl+→  Voltar: Ctrl+←  Campo: <Tab>  Abortar: <Esc>";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::SuggestingFeminine(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        title_area,
        _title_gap,
        label_area,
        _label_gap,
        _spacer,
        warn_area,
        fields_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);
    frame.render_widget(
        Paragraph::new(Line::styled(LABEL, theme.description)),
        label_area,
    );

    let conflict = model.conflicts.first();
    if let Some(conflict) = conflict {
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!(
                    "{} = {} (conflitando...)",
                    conflict.steno, conflict.existing_translation
                ),
                theme.conflict,
            )),
            warn_area,
        );
    }

    let [steno_area, word_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(fields_area);

    let steno_visual = if conflict.is_some() {
        InputVisual::Conflict
    } else if state.focused == AddField::Steno {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };
    let word_visual = if state.focused == AddField::Translation {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };

    frame.render_widget(
        TextInput::new(&state.steno, "esteno", steno_visual, theme),
        steno_area,
    );
    frame.render_widget(
        TextInput::new(&state.translation, "palavra", word_visual, theme),
        word_area,
    );

    frame.render_widget(Paragraph::new(Line::styled(HINT, theme.link)), hint_area);

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(word_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}
```

Register it in `stenust/src/ui/screens/mod.rs` (alphabetical, after `add_menu`):

```rust
pub mod feminine_step;
```

Add the `view` arm and import in `stenust/src/ui/view.rs`:

```rust
use crate::ui::screens::{
    add_entry, add_menu, conjugation_step, feminine_step, main_menu, plural_step, review_batch,
    search,
};
```
```rust
        AppFlow::SuggestingFeminine(_) => feminine_step::render(model, &theme, frame),
```

- [ ] **Step 7: Update the existing plural tests for the new step**

In `stenust/tests/tea_transitions.rs`, change the helper so it drives past the feminine step (the resulting plural state is identical to before):

```rust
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
```

In each of these tests, insert `let model = apply(model, Message::SkipFeminino);` immediately after the `Message::ConfirmEntry` line so they reach the plural step: `suggestion_navigation_moves_the_focused_column_and_fills_its_field`, `suggestion_navigation_wraps_around`, `a_conflicting_plural_blocks_the_step`, `a_plural_clashing_with_the_base_entry_is_caught`, `voltar_a_editar_rebuilds_candidates_from_the_base_word_not_the_plural`, `confirming_a_noun_detects_conflicts_in_the_suggested_plural_on_arrival`.

Example for `a_conflicting_plural_blocks_the_step`:

```rust
    let model = apply(start, Message::ConfirmEntry);
    let model = apply(model, Message::SkipFeminino);
    let model = apply(model, Message::EditInput(EditOp::End));
```

- [ ] **Step 8: Add the input-mapping test**

In `stenust/tests/input_mapping.rs`, add:

```rust
#[test]
fn feminine_step_maps_the_esteira_keys() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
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
```

(Match the existing import style in the file for `map_key`, `Model`, `AppFlow`, `Message`; if they are already imported at the top, drop the redundant `use`.)

- [ ] **Step 9: Add the screen test**

In `stenust/tests/ui_widgets.rs`, add:

```rust
fn feminine_model() -> Model {
    Model {
        flow: AppFlow::SuggestingFeminine(stenust::app::model::FeminineState {
            steno: AppTextInput::new("KTR*"),
            translation: AppTextInput::new("Doutora"),
            focused: AddField::Steno,
            base: ("KTR".to_string(), "Doutor".to_string()),
        }),
        ..Model::default()
    }
}

#[test]
fn feminine_screen_shows_the_fields_anchored_to_the_bottom() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::feminine_step::render(&feminine_model(), &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect();
    let screen = rows.join("\n");

    assert!(screen.contains("feminino"), "screen = {screen:?}");
    assert!(screen.contains("Doutora"), "screen = {screen:?}");
    assert!(screen.contains("esteno"), "screen = {screen:?}");
    assert!(screen.contains("palavra"), "screen = {screen:?}");

    let field_row = rows
        .iter()
        .position(|r| r.contains("Doutora"))
        .expect("the palavra field must render");
    assert!(
        field_row >= 18,
        "fields must sit near the bottom, got row {field_row}: {rows:?}"
    );
}
```

- [ ] **Step 10: Run the full suite, lint, format**

Run: `cargo test`
Expected: PASS (all suites green, only the 3 `steno.reduced` RF-04.1 tests stay `#[ignore]`).

Run: `cargo clippy --all-targets && cargo fmt --check`
Expected: clean.

- [ ] **Step 11: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/message.rs stenust/src/app/update.rs stenust/src/app/input.rs stenust/src/ui/view.rs stenust/src/ui/screens/mod.rs stenust/src/ui/screens/feminine_step.rs stenust/tests/tea_transitions.rs stenust/tests/input_mapping.rs stenust/tests/ui_widgets.rs
git commit -m "feat(feminine): offer the feminine noun form and its plural"
```

---

## Notes for the whole-branch review

- Drive the real `KeyEvent -> map_key -> update -> TestBackend` pipeline for the noun flow with and without an accepted feminine, and confirm the transactional invariant still holds (nothing reaches the dictionary or emits `Effect::SaveDictionary` except review Salvar).
- Confirm `map_key` and `view` remain exhaustive over `AppFlow` (no `_ =>` arm swallowing `SuggestingFeminine`).
- Manual smoke test on a throwaway dictionary only, never the real one at `C:\Users\gabri\repos\estenotipia-portugues\...`.
