# Pluralizacao e o primeiro passo da esteira - Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Sugerir plural de esteno e de palavra depois da entrada base de um substantivo, deixando o usuario aceitar, editar ou pular, e empilhar o que ele aceitar no lote transacional.

**Architecture:** TEA/FSM. Duas funcoes puras de dominio devolvem `Vec<String>` de candidatas; `AppFlow::SuggestingPlural(PluralState)` e um passo entre a entrada base e a tela de revisao; `detect_conflict_in` amplia a checagem para `dicionario` uniao `pending`, porque o lote ainda nao esta em disco.

**Tech Stack:** Rust 2024, Ratatui 0.30, crossterm 0.29. Nenhuma dependencia nova.

**Spec:** `docs/superpowers/specs/2026-07-22-pluralizacao-design.md`

## Global Constraints

- Todos os comandos rodam de `stenust/` (diretorio do pacote Cargo).
- Sem em dashes em codigo ou comentario. Use hifen, virgula, ou reescreva.
- Evite comentarios. Nomes claros e funcoes com uma responsabilidade so.
- Commits seguem Conventional Commits; o hook `cc-hook` rejeita fora do formato.
- Nunca adicione `Co-Authored-By: Claude` nem equivalente. Nunca faca `git add` de `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/`, `.superpowers/` ou `docs/example_dict.json`.
- `cargo test`, `cargo clippy -- -D warnings` e `cargo fmt --check` precisam passar antes de cada commit.
- `map_key` e `view` sao **exaustivos sobre `AppFlow`**, sem ramo coringa. Manter assim: os dois becos sem saida ja corrigidos neste projeto vieram de `_ =>` engolindo uma variante.
- O invariante do lote: **voltar um passo desempilha a entrada que aquele passo produziu**, entao `pending.len()` e sempre o numero de passos concluidos.
- `Effect::SaveDictionary` continua sendo emitido **so** pelo item Salvar da tela de revisao. Nada nesta fatia emite efeito.
- Cortar sufixo sempre por contagem de **caracteres**, nunca de bytes: `ão`, `ç` e vogais acentuadas sao multibyte, e fatiar por byte produz panico ou lixo.

---

### Task 1: Regras de pluralizacao

**Files:**
- Modify: `stenust/src/domain/pluralize.rs` (arquivo inteiro, hoje sao dois `todo!()`)
- Test: `stenust/tests/pluralization.rs`

**Interfaces:**
- Produces:
  - `pub fn pluralize_word(word: &str) -> Vec<String>`
  - `pub fn pluralize_steno(steno: &str) -> Vec<String>`

- [ ] **Step 1: Substituir a suite de testes inteira**

Reescreva `stenust/tests/pluralization.rs`. Os quatro testes existentes perdem o `#[ignore]` e passam a comparar contra `Vec<String>`, porque uma sugestao so nao atende: `-ao` tem tres plurais possiveis.

```rust
use stenust::domain::pluralize::{pluralize_steno, pluralize_word};

#[test]
fn pluralizes_words_ending_in_a_vowel_by_adding_s() {
    assert_eq!(pluralize_word("casa"), vec!["casas"]);
    assert_eq!(pluralize_word("gato"), vec!["gatos"]);
}

#[test]
fn pluralizes_words_ending_in_ao_to_oes() {
    assert_eq!(pluralize_word("visão"), vec!["visões"]);
}

#[test]
fn pluralizes_a_plain_steno_by_appending_s() {
    assert_eq!(pluralize_steno("VIH"), vec!["VIHS"]);
    assert_eq!(pluralize_steno("TERWP"), vec!["TERWPS"]);
}

#[test]
fn pluralizes_a_steno_ending_in_d_or_s_with_z() {
    assert_eq!(pluralize_steno("TO*D"), vec!["TO*DZ"]);
    assert_eq!(pluralize_steno("PO*D"), vec!["PO*DZ"]);
    assert_eq!(pluralize_steno("KREUS"), vec!["KREUSZ"]);
}

#[test]
fn pluralizes_a_steno_ending_in_z_by_inserting_s_before_it() {
    assert_eq!(pluralize_steno("AZ"), vec!["ASZ"]);
    assert_eq!(pluralize_steno("A*Z"), vec!["A*SZ"]);
    assert_eq!(pluralize_steno("KOEUZ"), vec!["KOEUSZ"]);
}

#[test]
fn cao_sao_and_zao_endings_are_unambiguous() {
    assert_eq!(pluralize_word("ação"), vec!["ações"]);
    assert_eq!(pluralize_word("profissão"), vec!["profissões"]);
    assert_eq!(pluralize_word("razão"), vec!["razões"]);
}

#[test]
fn other_ao_endings_offer_all_three_forms_most_common_first() {
    assert_eq!(
        pluralize_word("cidadão"),
        vec!["cidadões", "cidadãos", "cidadães"]
    );
}

#[test]
fn pluralizes_l_endings_with_their_own_vowel() {
    assert_eq!(pluralize_word("animal"), vec!["animais"]);
    assert_eq!(pluralize_word("papel"), vec!["papéis"]);
    assert_eq!(pluralize_word("lençol"), vec!["lençóis"]);
    assert_eq!(pluralize_word("paul"), vec!["pauis"]);
}

#[test]
fn pluralizes_m_endings_with_ns() {
    assert_eq!(pluralize_word("homem"), vec!["homens"]);
}

#[test]
fn pluralizes_r_z_and_n_endings_with_es() {
    assert_eq!(pluralize_word("mar"), vec!["mares"]);
    assert_eq!(pluralize_word("luz"), vec!["luzes"]);
}

#[test]
fn s_endings_offer_both_the_invariable_and_the_es_form() {
    assert_eq!(pluralize_word("lápis"), vec!["lápis", "lápises"]);
}

#[test]
fn x_endings_are_invariable() {
    assert_eq!(pluralize_word("tórax"), vec!["tórax"]);
}

#[test]
fn the_stem_keeps_its_original_case() {
    assert_eq!(pluralize_word("Visão"), vec!["Visões"]);
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test pluralization`
Expected: FAIL. Os testes compilam mas entram em panico com `not yet implemented: RF-01.4: suggest the Portuguese plural of a word`, porque as funcoes ainda sao `todo!()`.

- [ ] **Step 3: Implementar o modulo**

Substitua `stenust/src/domain/pluralize.rs` inteiro:

```rust
fn strip(word: &str, suffix_chars: usize) -> String {
    let keep = word.chars().count().saturating_sub(suffix_chars);
    word.chars().take(keep).collect()
}

pub fn pluralize_word(word: &str) -> Vec<String> {
    let lower = word.to_lowercase();

    if lower.ends_with("ção") || lower.ends_with("são") || lower.ends_with("zão") {
        return vec![format!("{}ões", strip(word, 2))];
    }
    if lower.ends_with("ão") {
        let stem = strip(word, 2);
        return vec![
            format!("{stem}ões"),
            format!("{stem}ãos"),
            format!("{stem}ães"),
        ];
    }
    if lower.ends_with("al") {
        return vec![format!("{}ais", strip(word, 2))];
    }
    if lower.ends_with("el") {
        return vec![format!("{}éis", strip(word, 2))];
    }
    if lower.ends_with("ol") {
        return vec![format!("{}óis", strip(word, 2))];
    }
    if lower.ends_with("ul") {
        return vec![format!("{}uis", strip(word, 2))];
    }
    if lower.ends_with('m') {
        return vec![format!("{}ns", strip(word, 1))];
    }
    if lower.ends_with('r') || lower.ends_with('z') || lower.ends_with('n') {
        return vec![format!("{word}es")];
    }
    if lower.ends_with('s') {
        return vec![word.to_string(), format!("{word}es")];
    }
    if lower.ends_with('x') {
        return vec![word.to_string()];
    }
    vec![format!("{word}s")]
}

pub fn pluralize_steno(steno: &str) -> Vec<String> {
    if steno.ends_with('Z') {
        return vec![format!("{}SZ", strip(steno, 1))];
    }
    if steno.ends_with('D') || steno.ends_with('S') {
        return vec![format!("{steno}Z")];
    }
    vec![format!("{steno}S")]
}
```

A ordem importa em dois pontos. `ção`, `são` e `zão` sao testados antes de `ão`, senao cairiam no ramo ambiguo de tres candidatas. E `Z` e testado antes de `D`/`S` no esteno, por clareza: sao conjuntos disjuntos, mas a leitura fica na mesma ordem da tabela do spec.

`ssão` nao precisa de ramo proprio: toda palavra terminada em `ssão` tambem termina em `são`.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test pluralization`
Expected: PASS, 13 passed, 0 ignored.

- [ ] **Step 5: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde. A contagem de `ignored` cai de 12 para 8.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/domain/pluralize.rs stenust/tests/pluralization.rs
git commit -m "feat(pluralize): suggest Portuguese plurals for words and stenos"
```

---

### Task 2: Conflito contra o lote pendente

**Files:**
- Modify: `stenust/src/domain/conflict.rs`
- Test: `stenust/tests/conflict_detection.rs`

**Interfaces:**
- Consumes: `Entry { pub steno: String, pub translation: String }`, `Dictionary::get`, `Dictionary::line_of`
- Produces: `pub fn detect_conflict_in(dictionary: &Dictionary, pending: &[Entry], steno: &str, translation: &str) -> Option<Conflict>`

`detect_conflict` continua existindo e continua servindo a entrada base. Esta task adiciona a versao que tambem enxerga o lote.

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/conflict_detection.rs`:

```rust
#[test]
fn detect_conflict_in_finds_a_clash_with_the_dictionary() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");

    let conflict = stenust::domain::conflict::detect_conflict_in(
        &dictionary,
        &[],
        "KAT",
        "gata",
    )
    .expect("expected a conflict against the dictionary");

    assert_eq!(conflict.existing_translation, "gato");
    assert_eq!(conflict.new_translation, "gata");
}

#[test]
fn detect_conflict_in_finds_a_clash_with_the_pending_batch() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    let conflict = stenust::domain::conflict::detect_conflict_in(
        &dictionary,
        &pending,
        "KAT",
        "gata",
    )
    .expect("a staged entry the dictionary has not seen must still conflict");

    assert_eq!(conflict.existing_translation, "gato");
}

#[test]
fn a_conflict_inside_the_batch_has_no_file_line() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    let conflict =
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAT", "gata")
            .expect("expected a conflict");

    assert_eq!(
        conflict.line, 0,
        "a staged entry is not in the file yet, so it has no line"
    );
}

#[test]
fn detect_conflict_in_is_quiet_when_nothing_clashes() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");
    let pending = vec![stenust::domain::entry::Entry::new("KATS", "gatos")];

    assert_eq!(
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAU", "cao"),
        None
    );
}

#[test]
fn an_identical_staged_entry_is_not_a_conflict() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    assert_eq!(
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAT", "gato"),
        None
    );
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test conflict_detection`
Expected: FAIL na compilacao, com `cannot find function 'detect_conflict_in' in module 'stenust::domain::conflict'`.

- [ ] **Step 3: Implementar**

Acrescente ao fim de `stenust/src/domain/conflict.rs`:

```rust
pub fn detect_conflict_in(
    dictionary: &Dictionary,
    pending: &[Entry],
    steno: &str,
    translation: &str,
) -> Option<Conflict> {
    if let Some(conflict) = detect_conflict(dictionary, steno, translation) {
        return Some(conflict);
    }
    pending
        .iter()
        .find(|entry| entry.steno == steno && entry.translation != translation)
        .map(|entry| Conflict {
            steno: steno.to_string(),
            existing_translation: entry.translation.clone(),
            new_translation: translation.to_string(),
            line: 0,
        })
}
```

O dicionario vem primeiro porque uma colisao com ele e mais informativa: tem numero de linha. Colisao dentro do lote sai com `line: 0`, que e o que `detect_conflict` ja faz quando `line_of` nao acha.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test conflict_detection`
Expected: PASS.

- [ ] **Step 5: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/domain/conflict.rs stenust/tests/conflict_detection.rs
git commit -m "feat(conflict): check candidates against the pending batch too"
```

---

### Task 3: Estado e transicoes do passo de plural

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/message.rs`
- Modify: `stenust/src/app/update.rs`
- Modify: `stenust/src/ui/view.rs` (ramo temporario)
- Modify: `stenust/src/app/input.rs` (ramo temporario)
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `pluralize_word`/`pluralize_steno` da Task 1; `detect_conflict_in` da Task 2
- Produces:
  - `pub struct PluralState { pub steno: TextInput, pub translation: TextInput, pub steno_candidates: Vec<String>, pub word_candidates: Vec<String>, pub steno_index: usize, pub word_index: usize, pub focused: AddField, pub category: Option<WordCategory> }`
  - `AppFlow::SuggestingPlural(PluralState)`
  - `Message::PreviousSuggestion`, `Message::NextSuggestion`, `Message::PreviousFlexao`
- Removido: `AddEntryState.flexao_index`

Os ramos que esta task adiciona em `view.rs` e `input.rs` sao **temporarios e propositais**: `AppFlow` ganhar uma variante quebra a compilacao dos dois, porque ambos sao exaustivos. As Tasks 4 e 6 os substituem. Nao restaure ramo coringa para contornar.

- [ ] **Step 1: Reescrever o teste de caracterizacao e escrever os novos**

Em `stenust/tests/tea_transitions.rs`, substitua `skip_flexao_advances_the_pipeline_without_inserting` (linha 48) inteiro por:

```rust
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
```

E acrescente ao fim do arquivo:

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
    apply(start, Message::ConfirmEntry)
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
fn confirming_a_verb_goes_straight_to_the_review() {
    let start = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: TextInput::new("SKREW"),
            translation: TextInput::new("escrevo"),
            category: Some(WordCategory::Verb),
            ..Default::default()
        }),
        ..Model::default()
    };

    let model = apply(start, Message::ConfirmEntry);

    assert!(matches!(model.flow, AppFlow::ReviewingBatch { .. }));
    assert_eq!(model.pending.len(), 1);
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

    assert!(model.pending.is_empty(), "stepping back pops what the step produced");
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
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test tea_transitions`
Expected: FAIL na compilacao, com `no variant named 'SuggestingPlural' found for enum 'AppFlow'` e `no variant or associated item named 'PreviousFlexao'`.

- [ ] **Step 3: Adicionar o estado**

Em `stenust/src/app/model.rs`, remova `pub flexao_index: usize,` de `AddEntryState`, deixando:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddEntryState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub category: Option<WordCategory>,
    pub focused: AddField,
}
```

Acrescente a struct nova depois de `AddEntryState`:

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
}
```

E acrescente a variante em `AppFlow`, depois de `AddingEntry`:

```rust
    SuggestingPlural(PluralState),
```

- [ ] **Step 4: Acrescentar as mensagens**

Em `stenust/src/app/message.rs`, acrescente as tres depois de `SkipFlexao`:

```rust
    PreviousFlexao,
    PreviousSuggestion,
    NextSuggestion,
```

- [ ] **Step 5: Ligar as transicoes**

Em `stenust/src/app/update.rs`, acrescente aos imports:

```rust
use crate::app::model::PluralState;
use crate::domain::conflict::detect_conflict_in;
use crate::domain::pluralize::{pluralize_steno, pluralize_word};
```

Troque o ramo `None =>` de dentro do `Message::ConfirmEntry` por:

```rust
                        None => {
                            model.conflicts.clear();
                            model
                                .pending
                                .push(Entry::new(steno.clone(), translation.clone()));
                            model.flow = if category == Some(WordCategory::Verb) {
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
                        }
```

Troque o braco `Message::AdvanceFlexao | Message::SkipFlexao` inteiro por:

```rust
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
            }
        }
        Message::NextSuggestion => move_suggestion(&mut model, 1),
        Message::PreviousSuggestion => move_suggestion(&mut model, -1),
```

No braco `Message::ToggleField`, acrescente o ramo do passo de plural:

```rust
        Message::ToggleField => {
            match &mut model.flow {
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
            }
        }
```

No braco `Message::EditInput`, acrescente o ramo do passo de plural ao `match &mut model.flow` existente, logo depois do de `AddingEntry`:

```rust
                AppFlow::SuggestingPlural(state) => match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                },
```

No braco `Message::Cancel`, acrescente `SuggestingPlural` aos dois lugares onde `ReviewingBatch` ja aparece, ficando:

```rust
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
```

Troque `recompute_conflicts` inteiro por:

```rust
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
```

E acrescente as duas funcoes novas ao fim do arquivo:

```rust
fn plural_state(
    steno: &str,
    translation: &str,
    category: Option<WordCategory>,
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
                state.translation =
                    TextInput::new(state.word_candidates[state.word_index].clone());
            }
        }
    }
    recompute_conflicts(model);
}
```

`rem_euclid` e o que faz `PreviousSuggestion` no indice 0 chegar ao ultimo em vez de estourar, porque em Rust `-1 % 3` e `-1`, nao `2`.

- [ ] **Step 6: Ramos temporarios para voltar a compilar**

Em `stenust/src/ui/view.rs`, acrescente:

```rust
        AppFlow::SuggestingPlural(_) => placeholder(frame),
```

Em `stenust/src/app/input.rs`, acrescente em `map_key`:

```rust
        AppFlow::SuggestingPlural(_) => map_add_entry_key(key),
```

Os dois sao substituidos nas Tasks 4 e 6.

- [ ] **Step 7: Rodar para ver passar**

Run: `cargo test --test tea_transitions`
Expected: PASS.

- [ ] **Step 8: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 9: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/message.rs stenust/src/app/update.rs stenust/src/ui/view.rs stenust/src/app/input.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): offer plural suggestions after a noun base entry"
```

---

### Task 4: Mapeamento de teclas do passo de plural

**Files:**
- Modify: `stenust/src/app/input.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `AppFlow::SuggestingPlural(PluralState)` e as tres mensagens novas da Task 3
- Produces: `fn map_plural_key(key: KeyEvent) -> Option<Message>` (privada), substituindo o ramo temporario da Task 3

Esta e a primeira tela do app a olhar `key.modifiers`. As outras ignoram.

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/input_mapping.rs`:

```rust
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
        Some(Message::EditInput(EditOp::Insert('+')))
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
    assert_eq!(map_key(&model, key(KeyCode::Tab)), Some(Message::ToggleField));
}

#[test]
fn esc_aborts_the_plural_step() {
    let model = plural_model();

    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test input_mapping`
Expected: FAIL. `ctrl_arrows_drive_the_pipeline_and_the_suggestions` falha com `left: Some(EditInput(Right)), right: Some(SkipFlexao)`, porque o ramo temporario da Task 3 roteia para `map_add_entry_key`, que ignora modificadores.

- [ ] **Step 3: Implementar o mapeamento**

Em `stenust/src/app/input.rs`, troque a primeira linha de import por:

```rust
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
```

Troque o ramo temporario em `map_key`:

```rust
        AppFlow::SuggestingPlural(_) => map_plural_key(key),
```

E acrescente a funcao no fim do arquivo:

```rust
fn map_plural_key(key: KeyEvent) -> Option<Message> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipFlexao),
            KeyCode::Left => Some(Message::PreviousFlexao),
            KeyCode::Down => Some(Message::NextSuggestion),
            KeyCode::Up => Some(Message::PreviousSuggestion),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::AdvanceFlexao),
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

O ramo de `CONTROL` vem primeiro e retorna cedo, entao `Ctrl+Left` nunca cai no `KeyCode::Left` de baixo. `-` e `+` chegam intactos ao `Char(c)`, que e o que o teste trava.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test input_mapping`
Expected: PASS.

- [ ] **Step 5: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/input.rs stenust/tests/input_mapping.rs
git commit -m "feat(input): map the plural step keys without stealing the hyphen"
```

---

### Task 5: Widget da coluna de sugestoes

**Files:**
- Create: `stenust/src/ui/widgets/suggestion_column.rs`
- Modify: `stenust/src/ui/widgets/mod.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `Theme { selected, normal, description }`
- Produces: `pub struct SuggestionColumn<'a>` com `pub fn new(header: &'a str, candidates: &'a [String], selected: usize, focused: bool, theme: &'a Theme) -> Self`, implementando `ratatui::widgets::Widget`

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/ui_widgets.rs`:

```rust
fn render_suggestion_column(
    header: &str,
    candidates: &[String],
    selected: usize,
    focused: bool,
    width: u16,
    height: u16,
) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            f.render_widget(
                stenust::ui::widgets::suggestion_column::SuggestionColumn::new(
                    header, candidates, selected, focused, &theme,
                ),
                f.area(),
            );
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

#[test]
fn a_focused_column_marks_the_selected_candidate() {
    let candidates = vec!["cidadões".to_string(), "cidadãos".to_string()];

    let rows = render_suggestion_column("[2]", &candidates, 1, true, 30, 5);

    assert!(rows[0].contains("[2]"), "rows = {rows:?}");
    let marked: Vec<&String> = rows
        .iter()
        .filter(|row| row.trim_start().starts_with('>'))
        .collect();
    assert_eq!(marked.len(), 1, "rows = {rows:?}");
    assert!(marked[0].contains("cidadãos"), "rows = {rows:?}");
}

#[test]
fn an_unfocused_column_marks_nothing() {
    let candidates = vec!["cidadões".to_string(), "cidadãos".to_string()];

    let rows = render_suggestion_column("[2]", &candidates, 1, false, 30, 5);

    assert!(
        rows.iter().all(|row| !row.trim_start().starts_with('>')),
        "an unfocused column must not show a cursor: {rows:?}"
    );
    assert!(
        rows.iter().any(|row| row.contains("cidadãos")),
        "it still lists its candidates: {rows:?}"
    );
}

#[test]
fn the_focused_header_is_styled_differently_from_the_unfocused_one() {
    let theme = Theme::default();
    let candidates = vec!["gatos".to_string()];
    let mut colours = Vec::new();
    for focused in [true, false] {
        let backend = TestBackend::new(30, 5);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    stenust::ui::widgets::suggestion_column::SuggestionColumn::new(
                        "[1]",
                        &candidates,
                        0,
                        focused,
                        &theme,
                    ),
                    f.area(),
                );
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        colours.push(buf.cell((0, 0)).unwrap().fg);
    }

    assert_ne!(colours[0], colours[1]);
}

#[test]
fn an_empty_column_renders_only_its_header() {
    let rows = render_suggestion_column("[1]", &[], 0, true, 30, 5);

    assert!(rows[0].contains("[1]"), "rows = {rows:?}");
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test ui_widgets`
Expected: FAIL na compilacao, com `could not find 'suggestion_column' in 'widgets'`.

- [ ] **Step 3: Criar o widget**

Crie `stenust/src/ui/widgets/suggestion_column.rs`:

```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct SuggestionColumn<'a> {
    header: &'a str,
    candidates: &'a [String],
    selected: usize,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> SuggestionColumn<'a> {
    pub fn new(
        header: &'a str,
        candidates: &'a [String],
        selected: usize,
        focused: bool,
        theme: &'a Theme,
    ) -> Self {
        Self {
            header,
            candidates,
            selected,
            focused,
            theme,
        }
    }
}

impl Widget for SuggestionColumn<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let header_style = if self.focused {
            self.theme.selected
        } else {
            self.theme.normal
        };

        let mut lines = vec![
            Line::styled(self.header, header_style),
            Line::raw(""),
        ];

        for (index, candidate) in self.candidates.iter().enumerate() {
            let active = self.focused && index == self.selected;
            let prefix = if active { "> " } else { "  " };
            let style = if active {
                self.theme.selected
            } else {
                self.theme.description
            };
            lines.push(Line::from(vec![
                Span::styled(prefix, header_style),
                Span::styled(candidate.clone(), style),
            ]));
        }

        Paragraph::new(lines).render(area, buf);
    }
}
```

- [ ] **Step 4: Exportar o modulo**

Em `stenust/src/ui/widgets/mod.rs`:

```rust
pub mod footer;
pub mod menu;
pub mod result_list;
pub mod suggestion_column;
pub mod text_input;
pub mod title_banner;
```

- [ ] **Step 5: Rodar para ver passar**

Run: `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 7: Commit**

```bash
git add stenust/src/ui/widgets/suggestion_column.rs stenust/src/ui/widgets/mod.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add the suggestion column widget"
```

---

### Task 6: Tela do passo de plural

**Files:**
- Create: `stenust/src/ui/screens/plural_step.rs`
- Modify: `stenust/src/ui/screens/mod.rs`
- Modify: `stenust/src/ui/view.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `SuggestionColumn::new` da Task 5; `PluralState` da Task 3; `TextInput`, `InputVisual` e `cursor_position` de `ui::widgets::text_input`; `TitleBanner`
- Produces: `pub fn render(model: &Model, theme: &Theme, frame: &mut Frame)` em `ui::screens::plural_step`

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/ui_widgets.rs`:

```rust
fn plural_screen_rows(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::plural_step::render(model, &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

fn plural_model() -> Model {
    Model {
        flow: AppFlow::SuggestingPlural(stenust::app::model::PluralState {
            steno: AppTextInput::new("KATS"),
            translation: AppTextInput::new("gatos"),
            steno_candidates: vec!["KATS".to_string()],
            word_candidates: vec!["gatos".to_string()],
            steno_index: 0,
            word_index: 0,
            focused: AddField::Steno,
            category: None,
        }),
        ..Model::default()
    }
}

#[test]
fn plural_screen_shows_both_columns_and_both_fields() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(screen.contains("[1]"), "screen = {screen:?}");
    assert!(screen.contains("[2]"), "screen = {screen:?}");
    assert!(screen.contains("KATS"), "screen = {screen:?}");
    assert!(screen.contains("gatos"), "screen = {screen:?}");
    assert!(screen.contains("esteno"), "screen = {screen:?}");
    assert!(screen.contains("palavra"), "screen = {screen:?}");
}

#[test]
fn plural_screen_labels_the_step() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(screen.contains("pluraliza"), "screen = {screen:?}");
}

#[test]
fn plural_screen_shows_the_conflict_warning() {
    let mut model = plural_model();
    model.conflicts = vec![stenust::domain::conflict::Conflict {
        steno: "KATS".to_string(),
        existing_translation: "gatas".to_string(),
        new_translation: "gatos".to_string(),
        line: 42,
    }];

    let screen = plural_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("gatas"), "screen = {screen:?}");
}

#[test]
fn plural_screen_does_not_promise_a_help_key() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(
        !screen.contains("Ajuda"),
        "help has no design yet, so the hint must not advertise it: {screen:?}"
    );
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test ui_widgets`
Expected: FAIL na compilacao, com `could not find 'plural_step' in 'screens'`.

- [ ] **Step 3: Criar a tela**

Crie `stenust/src/ui/screens/plural_step.rs`:

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::suggestion_column::SuggestionColumn;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

const LABEL: &str = "Sugestoes (pluralizacao):";
const HINT: &str =
    "Abortar: <Esc>   Pular: <Ctrl+Right>   Voltar: <Ctrl+Left>   Sugestoes: <Ctrl+Up/Down>";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::SuggestingPlural(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        title_area,
        _title_gap,
        label_area,
        _label_gap,
        columns_area,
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

    let [steno_column, word_column] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(columns_area);

    frame.render_widget(
        SuggestionColumn::new(
            "[1]",
            &state.steno_candidates,
            state.steno_index,
            state.focused == AddField::Steno,
            theme,
        ),
        steno_column,
    );
    frame.render_widget(
        SuggestionColumn::new(
            "[2]",
            &state.word_candidates,
            state.word_index,
            state.focused == AddField::Translation,
            theme,
        ),
        word_column,
    );

    let conflict = model.conflicts.first();
    if let Some(c) = conflict {
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!("{} = {} (conflitando...)", c.steno, c.existing_translation),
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

    frame.render_widget(
        Paragraph::new(Line::styled(HINT, theme.link)),
        hint_area,
    );

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(word_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}
```

- [ ] **Step 4: Exportar e ligar na view**

Em `stenust/src/ui/screens/mod.rs`:

```rust
pub mod add_entry;
pub mod add_menu;
pub mod main_menu;
pub mod plural_step;
pub mod review_batch;
pub mod search;
```

Em `stenust/src/ui/view.rs`, troque o import e o ramo temporario da Task 3:

```rust
use crate::ui::screens::{add_entry, add_menu, main_menu, plural_step, review_batch, search};
```

```rust
        AppFlow::SuggestingPlural(_) => plural_step::render(model, &theme, frame),
```

- [ ] **Step 5: Rodar para ver passar**

Run: `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 7: Verificacao manual na TUI**

Testes de render nao pegam erro de layout nem de roteamento de tecla. Rode contra um dicionario descartavel, **nunca** contra o dicionario real:

Run: `cargo run -- /tmp/stenust-plural.json`

Confirme, um a um:

1. Menu, `adicionar`, `substantivo`, digitar `KAT` e `gato`, Enter abre a tela de sugestoes.
2. A coluna `[1]` mostra `KATS`, a `[2]` mostra `gatos`, e os dois campos ja vem preenchidos.
3. `Tab` alterna qual cabecalho fica destacado e onde o cursor `>` aparece.
4. Digitar `-` no campo esteno insere o hifen; **nao** navega sugestao.
5. `Ctrl+Down` e `Ctrl+Up` circulam a coluna focada e atualizam o campo dela.
6. Com um substantivo em `-ao`, por exemplo `cidadão`, a coluna `[2]` mostra tres candidatas.
7. `Ctrl+Right` vai para a revisao com **uma** entrada, so a base.
8. `Ctrl+Left` volta para a tela de entrada com `KAT` e `gato` preenchidos.
9. `Enter` vai para a revisao com **duas** entradas, base e plural.
10. Na revisao, `Voltar a Editar` reabre a tela de sugestoes, nao o editor simples.
11. Salvar grava as duas; confira abrindo `/tmp/stenust-plural.json`.
12. Cadastrar um verbo pula a tela de sugestoes e vai direto para a revisao.

Se qualquer item falhar, pare e relate antes de commitar.

- [ ] **Step 8: Commit**

```bash
git add stenust/src/ui/screens/plural_step.rs stenust/src/ui/screens/mod.rs stenust/src/ui/view.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add the plural suggestion screen"
```

---

## Verificacao final

- [ ] **Suite completa e limpa**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: verde, com 8 testes ainda `#[ignore]` (5 `conjugation`, 3 `steno_representation`). Os 4 de `pluralization` sairam nesta fatia.

- [ ] **Confirmar que o campo orfao sumiu**

Run: `grep -rn "flexao_index" stenust/src stenust/tests`
Expected: nenhuma ocorrencia.

- [ ] **Confirmar que so o Salvar escreve**

Run: `grep -c "Effect::SaveDictionary" stenust/src/app/update.rs`
Expected: `1`.

- [ ] **Confirmar que os matches seguem exaustivos**

Run: `grep -n "_ =>" stenust/src/ui/view.rs`
Expected: nenhuma ocorrencia.
