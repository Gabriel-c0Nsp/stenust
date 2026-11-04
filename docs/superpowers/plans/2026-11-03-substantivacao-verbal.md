# Substantivação Verbal Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a esteira do verbo termina com dois passos: a substantivação (esteno raiz + `-S`, palavra vazia) e o plural dela (esteno `-SZ`, candidatas de `pluralize_word`). O plural só aparece quando a substantivação é aceita.

**Architecture:** o domínio ganha `add_final_s`, no molde de `add_asterisk`, e `pluralize_steno` para de gerar `SSZ`. Na camada `app`, os passos novos são derivados da posição em `ConjugationState::current_step`; `load_step`, `advance_conjugation` e `PreviousConjugacao` decidem por ele. Voltar passa a restaurar o valor aceito em qualquer passo. A tela só troca o rótulo.

**Tech Stack:** Rust 2024, ratatui 0.30, crossterm 0.29.

**Spec:** `docs/superpowers/specs/2026-11-03-substantivacao-verbal-design.md`

## Global Constraints

- Todos os comandos `cargo` rodam de dentro de `stenust/` (diretório do pacote).
- Sem em dash (—) em código ou comentário.
- Evitar comentários. Nomes claros, funções curtas.
- Commits em Conventional Commits (`<tipo>(<escopo>): <descrição>`), em inglês, como o histórico.
- Nunca creditar Claude em commit, PR ou doc (sem `Co-Authored-By`, sem `Claude-Session`, sem rodapé "Generated with Claude Code").
- Nunca dar `git add` em `docs/requisitos.md`: a working tree carrega alterações de outra branch (forma reduzida). Adicionar sempre arquivos por caminho, nunca `git add -A` ou `git add .`.
- Ordem canônica do toque: esquerda `S K T F P L R`, meio `A O * E U`, direita `R W B P G H T S D Z`. Não há `F` no banco direito (o F da apostila é `RW`).
- Total do contador = flexões habilitadas + 2, fixo desde o primeiro passo.
- Rótulos exatos: `Flexão {pos}/{total}: {slot}`, `Substantivação {pos}/{total}`, `Plural da substantivação {pos}/{total}`.
- Rodar `cargo fmt` e `cargo clippy --all-targets` antes de cada commit.

## Review Focus

1. Palavra digitada com espaço antes ou depois (o Plover insere espaço a cada toque): o espaço não entra na entrada nem no plural derivado (`" reclamação "` vira `reclamação` e `reclamações`). Teste na Task 2.
2. Raiz que já termina em `S` (`ST-S`): a sugestão fica igual à raiz e aparece como conflito com o `presente_eu` já decidido. Teste na Task 2.
3. Raiz terminada em `D` ou `Z` (`ABPD`, `KTEUZ`): o `S` entra antes, na ordem canônica, e o plural não vira `SSZ`. Testes na Task 1.
4. Esteno do plural já mapeado no dicionário: o conflito aparece na chegada ao passo do plural. Teste na Task 2.
5. Esc no passo do plural descarta o lote inteiro, como nos outros passos. Teste na Task 2.

---

## File Structure

| arquivo | mudança |
|---|---|
| `stenust/src/domain/steno.rs` | nova `add_final_s` |
| `stenust/src/domain/pluralize.rs` | `pluralize_steno` devolve o próprio esteno quando ele termina em `SZ` |
| `stenust/src/app/model.rs` | `VerbStep`, `ConjugationState::total_steps`, `ConjugationState::current_step` |
| `stenust/src/app/update.rs` | `load_step`, `advance_conjugation`, `AdvanceConjugacao` (trim da palavra), `PreviousConjugacao` (restaura) |
| `stenust/src/ui/screens/conjugation_step.rs` | rótulo por `current_step` |
| `stenust/tests/steno_canonical.rs`, `pluralization.rs`, `tea_transitions.rs`, `ui_widgets.rs` | testes |

---

### Task 1: `-S` final e plural `-SZ` no domínio

**Files:**
- Modify: `stenust/src/domain/steno.rs` (junto de `add_asterisk`, fim do arquivo)
- Modify: `stenust/src/domain/pluralize.rs:47-55`
- Test: `stenust/tests/steno_canonical.rs`
- Test: `stenust/tests/pluralization.rs`

**Interfaces:**
- Consumes: nada.
- Produces:
  - `pub fn add_final_s(stroke: &str) -> String` em `domain::steno`
  - `pluralize_steno(steno: &str) -> Vec<String>` (assinatura inalterada): `"KTEUSZ"` devolve `vec!["KTEUSZ"]`

- [ ] **Step 1: Escrever os testes de `add_final_s`**

Em `stenust/tests/steno_canonical.rs`, importar `add_final_s` junto de `add_asterisk` e acrescentar:

```rust
#[test]
fn final_s_joins_the_right_bank_of_the_root() {
    assert_eq!(add_final_s("TERBG"), "TERBGS");
    assert_eq!(add_final_s("RERW"), "RERWS");
    assert_eq!(add_final_s("-R"), "-RS");
}

#[test]
fn final_s_on_a_stroke_without_a_vowel_keeps_the_hyphen() {
    assert_eq!(add_final_s("SP"), "SP-S");
}

#[test]
fn final_s_sits_before_d_and_z_in_canonical_order() {
    assert_eq!(add_final_s("ABPD"), "ABPSD");
    assert_eq!(add_final_s("KTEUZ"), "KTEUSZ");
}

#[test]
fn final_s_is_idempotent() {
    assert_eq!(add_final_s("ST-S"), "ST-S");
    assert_eq!(add_final_s(&add_final_s("TERBG")), "TERBGS");
}

#[test]
fn final_s_drops_whitespace() {
    assert_eq!(add_final_s(" TERBG"), "TERBGS");
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test steno_canonical`
Expected: erro de compilação `cannot find function add_final_s`.

- [ ] **Step 3: Implementar `pub fn add_final_s(stroke: &str) -> String` em `stenust/src/domain/steno.rs`**

Mesmo molde de `add_asterisk`: `parse_stroke`, acrescentar `'S'` a `right` só se ainda não estiver lá, reordenar `right` com `order_index(&RIGHT, ..)` e `render()`.

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test --test steno_canonical`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add stenust/src/domain/steno.rs stenust/tests/steno_canonical.rs
git commit -m "feat(steno): add the final S that substantivates a root"
```

- [ ] **Step 6: Escrever os testes do plural**

Em `stenust/tests/pluralization.rs`:

```rust
#[test]
fn the_plural_of_a_substantivated_steno_adds_z() {
    assert_eq!(pluralize_steno("TERBGS"), vec!["TERBGSZ"]);
    assert_eq!(pluralize_steno("SP-S"), vec!["SP-SZ"]);
}

#[test]
fn a_steno_already_ending_in_sz_has_no_distinct_plural() {
    assert_eq!(pluralize_steno("KTEUSZ"), vec!["KTEUSZ"]);
}
```

- [ ] **Step 7: Rodar e ver só o segundo falhar**

Run: `cargo test --test pluralization`
Expected: `the_plural_of_a_substantivated_steno_adds_z` passa (fixa o RF-01.14); `a_steno_already_ending_in_sz_has_no_distinct_plural` falha com `["KTEUSSZ"]`.

- [ ] **Step 8: Corrigir `pluralize_steno`**

Primeira regra da função: se `steno.ends_with("SZ")`, devolve `vec![steno.to_string()]`.

- [ ] **Step 9: Rodar a suíte inteira**

Run: `cargo test`
Expected: tudo PASS.

- [ ] **Step 10: Commit**

```bash
git add stenust/src/domain/pluralize.rs stenust/tests/pluralization.rs
git commit -m "fix(pluralize): keep a steno that already ends in SZ"
```

---

### Task 2: Passos de substantivação na esteira

**Files:**
- Modify: `stenust/src/app/model.rs:58-70`
- Modify: `stenust/src/app/update.rs:323-342` (`AdvanceConjugacao`), `:571-582` (`load_step`), `:601-635` (`advance_conjugation`)
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `add_final_s` (Task 1), `pluralize_steno`, `pluralize_word`.
- Produces (em `app::model`):
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum VerbStep<'a> { Flexao(&'a Flexao), Substantivacao, PluralSubstantivacao }`
  - `impl ConjugationState { pub fn total_steps(&self) -> usize; pub fn current_step(&self) -> Option<VerbStep<'_>>; }`
    - `total_steps` = `flexoes.len() + 2`
    - `current_step`: `index < flexoes.len()` dá `Flexao(&flexoes[index])`; `index == flexoes.len()` dá `Substantivacao`; `index == flexoes.len() + 1` dá `PluralSubstantivacao`; além disso, `None`.

- [ ] **Step 1: Ajustar os helpers e os testes que esperavam a revisão logo após a última flexão**

Em `stenust/tests/tea_transitions.rs`:
- Importar `ConjugationState` e `VerbStep` na linha de `stenust::app::model`.
- Trocar o corpo de `verb_model` (linha 1083) por uma chamada a um helper novo, e acrescentar os outros helpers:

```rust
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
    text.chars()
        .fold(model, |m, c| apply(m, Message::EditInput(EditOp::Insert(c))))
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
```

- Em `accepting_each_flexao_fills_the_batch_and_reaches_review`, `skipping_a_flexao_leaves_it_out_of_the_batch` e `re_editing_a_verb_batch_after_skipping_presente_eu_rebuilds_from_the_original_raiz`, inserir `let (m, _) = update(m, Message::SkipConjugacao);` logo antes do `assert!(matches!(m.flow, AppFlow::ReviewingBatch { .. }))`.

- [ ] **Step 2: Escrever os testes dos passos novos**

```rust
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
        vec![Entry::new("-R", "reclamo"), Entry::new("-R/*EU", "reclamei")]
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
```

Testes do Review Focus:

```rust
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
```

- [ ] **Step 3: Rodar e ver falhar**

Run: `cargo test --test tea_transitions`
Expected: erro de compilação `cannot find type VerbStep` / `no method named current_step`.

- [ ] **Step 4: Implementar `VerbStep`, `total_steps` e `current_step` em `stenust/src/app/model.rs`**

Assinaturas e regras no bloco Interfaces desta tarefa.

- [ ] **Step 5: Fazer `load_step` decidir por `current_step` em `stenust/src/app/update.rs`**

Primeiro calcular `(steno: String, words: Vec<String>)` a partir do passo, depois atribuir os campos, para não segurar o empréstimo de `state`:
- `Flexao(f)`: `f.steno` e `f.words`, como hoje.
- `Substantivacao`: `add_final_s(&state.raiz_steno)` e lista vazia.
- `PluralSubstantivacao`: a entrada aceita em `state.decided.last()`; esteno = primeiro de `pluralize_steno(&entry.steno)`, palavras = `pluralize_word(&entry.translation)`. Sem entrada aceita, retorna sem mexer em nada.
- `None`: retorna.

Depois: `steno`, `translation` (primeira palavra ou vazio), `word_candidates`, `word_index = 0`. Foco em `AddField::Translation` nos dois passos novos e, em `Flexao`, só com mais de uma candidata (regra atual).

- [ ] **Step 6: Encerrar a esteira ao pular a substantivação, em `advance_conjugation`**

Antes de registrar a decisão, guardar `skipped_substantivacao = decision.is_none() && matches!(state.current_step(), Some(VerbStep::Substantivacao))`. A esteira termina quando `state.index >= state.total_steps()` ou `skipped_substantivacao`. O resto do encerramento não muda.

- [ ] **Step 7: Aparar a palavra ao aceitar, no braço `AdvanceConjugacao`**

`let translation = state.translation.value().trim().to_string();` no lugar da cópia crua. Vale para todos os passos da esteira.

- [ ] **Step 8: Rodar e ver passar**

Run: `cargo test`
Expected: tudo PASS.

- [ ] **Step 9: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): end the verb esteira with the substantivation steps"
```

---

### Task 3: Voltar restaura o valor aceito

**Files:**
- Modify: `stenust/src/app/update.rs:348-358` (`PreviousConjugacao`)
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `load_step`, `conjugation_state`, `at_plural`, `type_text`, `gerundio_table` (Task 2 e testes existentes).
- Produces: `fn restore_decision(state: &mut ConjugationState, entry: Entry)` privada em `update.rs`.

- [ ] **Step 1: Escrever os testes**

```rust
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
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test tea_transitions going_back`
Expected: `going_back_from_the_plural_restores_the_typed_substantivacao`, `going_back_restores_an_edited_flexao` e `going_back_to_an_accepted_candidate_points_at_it` falham; os demais `going_back_*` passam.

- [ ] **Step 3: Implementar**

No braço `PreviousConjugacao`: recuar o índice, `let restored = state.decided.pop().flatten();`, chamar `load_step(state)` e, se houver `restored`, chamar `restore_decision(state, entry)`. `restore_decision` atribui `steno` e `translation` da entrada e põe `word_index` na posição da candidata igual à palavra, ou 0.

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test`
Expected: tudo PASS, inclusive `going_back_a_step_reloads_the_candidates_from_scratch` e `going_back_pops_the_last_decision`, que seguem válidos.

- [ ] **Step 5: Commit**

```bash
git add stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): restore the accepted value when going back in the esteira"
```

---

### Task 4: Rótulos da esteira na tela

**Files:**
- Modify: `stenust/src/ui/screens/conjugation_step.rs:47-60`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `VerbStep`, `ConjugationState::current_step`, `ConjugationState::total_steps` (Task 2).
- Produces: `fn step_label(state: &ConjugationState) -> String` privada na tela.

- [ ] **Step 1: Escrever os testes**

Em `stenust/tests/ui_widgets.rs`, importar `crossterm::event::{KeyCode, KeyEvent}`, `stenust::app::input::map_key`, `stenust::app::update::update` e `stenust::domain::entry::WordCategory`. Acrescentar um helper e os testes:

```rust
fn conjugation_model_at(index: usize) -> Model {
    let mut model = conjugation_model(&["reclamo"]);
    if let AppFlow::ConjugatingVerb(state) = &mut model.flow {
        state.index = index;
    }
    model
}

#[test]
fn conjugation_screen_counts_the_two_substantivacao_steps() {
    let screen = conjugation_screen_rows(&conjugation_model_at(0), 80, 24).join("\n");
    assert!(screen.contains("Flexão 1/3: gerundio"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_labels_the_substantivacao_step() {
    let screen = conjugation_screen_rows(&conjugation_model_at(1), 80, 24).join("\n");
    assert!(screen.contains("Substantivação 2/3"), "screen = {screen:?}");
    assert!(!screen.contains("Flexão"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_labels_the_plural_of_the_substantivacao() {
    let screen = conjugation_screen_rows(&conjugation_model_at(2), 80, 24).join("\n");
    assert!(screen.contains("Plural da substantivação 3/3"), "screen = {screen:?}");
}

#[test]
fn enter_through_the_default_flexoes_lands_on_the_substantivacao_screen() {
    let mut model = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("-R"),
            translation: AppTextInput::new("reclamo"),
            category: Some(WordCategory::Verb),
            focused: AddField::Steno,
        }),
        ..Model::default()
    };
    for _ in 0..14 {
        let message = map_key(&model, KeyEvent::from(KeyCode::Enter)).unwrap();
        model = update(model, message).0;
    }
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");
    assert!(screen.contains("Substantivação 14/15"), "screen = {screen:?}");
    assert!(screen.contains("-RS"), "screen = {screen:?}");
}
```

As 14 teclas Enter são 1 `ConfirmEntry` e 13 `AdvanceConjugacao`, uma por flexão do `ConjugationTable::default()`.

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test ui_widgets -- conjugation_screen enter_through`
Expected: os três testes de rótulo e o de pipeline falham (a tela ainda mostra `Flexão 1/1`, com o total sem os dois passos novos).

- [ ] **Step 3: Implementar `step_label`**

`pos = (state.index + 1).min(total)`, `total = state.total_steps()`, e um `match state.current_step()` que produz os três rótulos exatos de Global Constraints; `None` dá string vazia. O `render` usa `step_label(state)` no lugar do `format!` atual.

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test`
Expected: tudo PASS.

- [ ] **Step 5: Commit**

```bash
git add stenust/src/ui/screens/conjugation_step.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): label the substantivation steps in the esteira"
```

---

## Verificação final

- [ ] `cargo fmt --check`: sem diferença.
- [ ] `cargo clippy --all-targets -- -D warnings`: sem aviso.
- [ ] `cargo test`: tudo PASS (os 3 ignorados da forma reduzida continuam ignorados).
- [ ] `git status --short`: só `docs/requisitos.md` modificado, fora de qualquer commit desta branch.
- [ ] Rodar a TUI com um dicionário temporário, cadastrar um verbo, passar pelas 13 flexões e conferir `Substantivação 14/15`, o pular indo direto à revisão, e o plural `15/15` depois de aceitar.
