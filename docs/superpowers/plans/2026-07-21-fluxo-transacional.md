# Fluxo transacional de adicao - Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Trocar a escrita imediata de `ConfirmEntry` por um lote pendente em memoria mais uma tela de revisao, de modo que o disco so seja tocado quando o usuario escolher Salvar.

**Architecture:** TEA/FSM. `Model` ganha `pending: Vec<Entry>` e `AppFlow` ganha `ReviewingBatch`. `ConfirmEntry` passa a empilhar e a devolver `None`; o unico emissor de `Effect::SaveDictionary` passa a ser o item Salvar do menu de revisao. A tela nova reusa o widget `Menu` e nao precisa de mensagem nova.

**Tech Stack:** Rust 2024, Ratatui 0.30, crossterm 0.29. Nenhuma dependencia nova.

**Spec:** `docs/superpowers/specs/2026-07-21-fluxo-transacional-design.md`

## Global Constraints

- Todos os comandos rodam de `stenust/` (diretorio do pacote Cargo).
- Sem em dashes em codigo ou comentario. Use hifen, virgula, ou reescreva.
- Evite comentarios. Nomes claros e funcoes com uma responsabilidade so.
- Commits seguem Conventional Commits; o hook `cc-hook` rejeita fora do formato.
- Nunca adicione `Co-Authored-By: Claude` nem equivalente. Nunca faca `git add` de `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/` ou `.superpowers/`.
- `cargo test`, `cargo clippy -- -D warnings` e `cargo fmt --check` precisam passar antes de cada commit.
- `map_key` e `view` sao **exaustivos sobre `AppFlow`**, sem ramo coringa. Manter assim: os dois becos sem saida ja corrigidos neste projeto vieram de `_ =>` engolindo uma variante.
- O invariante central: **nada e escrito no dicionario sem confirmacao explicita**. `ConfirmEntry` devolve `None` sempre; so Salvar emite `Effect::SaveDictionary`.
- Menu de revisao tem 3 itens, na ordem: Salvar, Voltar a Editar, Cancelar.

---

### Task 1: Lote pendente e `ConfirmEntry` que empilha

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/update.rs`
- Modify: `stenust/src/ui/view.rs` (ramo temporario)
- Modify: `stenust/src/app/input.rs` (ramo temporario)
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `Entry { pub steno: String, pub translation: String }` e `Entry::new(impl Into<String>, impl Into<String>)` de `domain::entry`; `WordCategory` (deriva `Clone`, `PartialEq`, `Eq`)
- Produces:
  - `Model.pending: Vec<Entry>`
  - `AppFlow::ReviewingBatch { selection: usize, category: Option<WordCategory> }`
  - `ConfirmEntry` empilha em `pending`, vai para `ReviewingBatch { selection: 0, category }` e devolve `None`

Os ramos que esta task adiciona em `view.rs` e `input.rs` sao **temporarios e propositais**: `AppFlow` ganhar uma variante quebra a compilacao dos dois, porque ambos sao exaustivos. As Tasks 3 e 4 os substituem pelos definitivos. Nao remova a exaustividade para contornar.

- [ ] **Step 1: Reescrever os tres testes de caracterizacao**

Em `stenust/tests/tea_transitions.rs`, acrescente `Entry` ao import de `domain::entry`:

```rust
use stenust::domain::entry::{Entry, WordCategory};
```

Substitua `confirm_entry_inserts_into_the_dictionary` (linha 65) inteiro por:

```rust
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

    assert_eq!(effect, None, "confirming stages, it must not request a save");
    assert_eq!(
        model.dictionary.get("KAT"),
        None,
        "nothing reaches the dictionary before Salvar"
    );
    assert_eq!(model.pending, vec![Entry::new("KAT", "gato")]);
}
```

Substitua `confirm_entry_without_conflict_returns_to_add_menu` (linha 266) inteiro por:

```rust
#[test]
fn confirm_entry_without_conflict_opens_the_review_screen() {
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

    assert_eq!(
        model.flow,
        AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Noun),
        }
    );
}
```

Substitua `confirming_a_clean_entry_requests_a_save` (linha 283) inteiro por:

```rust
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
```

- [ ] **Step 2: Reforcar os cinco testes de bloqueio**

Estes ja passam e continuam passando; ganham uma assercao que trava o comportamento novo. Acrescente esta linha ao fim do corpo de cada um dos cinco:

```rust
    assert!(model.pending.is_empty(), "a blocked entry must not be staged");
```

Os cinco sao, por nome:
- `confirming_a_conflicting_entry_requests_no_save`
- `confirm_entry_with_both_fields_empty_inserts_nothing`
- `confirm_entry_with_empty_steno_and_filled_translation_inserts_nothing`
- `confirm_entry_with_filled_steno_and_empty_translation_inserts_nothing`
- `confirm_entry_with_whitespace_only_values_inserts_nothing`

- [ ] **Step 3: Rodar para ver falhar**

Run: `cargo test --test tea_transitions`
Expected: FAIL na compilacao, com `no field 'pending' on type 'Model'` e `no variant named 'ReviewingBatch' found for enum 'AppFlow'`.

- [ ] **Step 4: Adicionar o campo e a variante**

Em `stenust/src/app/model.rs`, troque o import de `entry`:

```rust
use crate::domain::entry::{Entry, WordCategory};
```

Troque `AppFlow` por:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppFlow {
    #[default]
    Browsing,
    AddMenu {
        selection: usize,
    },
    AddingEntry(AddEntryState),
    ReviewingBatch {
        selection: usize,
        category: Option<WordCategory>,
    },
    ResolvingConflict,
    Searching(SearchState),
}
```

Troque `Model` por:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub conflicts: Vec<Conflict>,
    pub pending: Vec<Entry>,
}
```

- [ ] **Step 5: Fazer `ConfirmEntry` empilhar**

Em `stenust/src/app/update.rs`, acrescente `Entry` ao import de `entry`:

```rust
use crate::domain::entry::{Entry, WordCategory};
```

Troque o braco `Message::ConfirmEntry` inteiro por:

```rust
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
```

Nao ha mais `model.dictionary.insert` nem `effect = Some(...)` neste braco.

- [ ] **Step 6: Ramos temporarios para voltar a compilar**

Em `stenust/src/ui/view.rs`, acrescente o ramo antes de `ResolvingConflict`:

```rust
        AppFlow::ReviewingBatch { .. } => placeholder(frame),
```

Em `stenust/src/app/input.rs`, acrescente o ramo em `map_key`:

```rust
        AppFlow::ReviewingBatch { .. } => map_menu_key(key),
```

Os dois sao substituidos nas Tasks 3 e 4.

- [ ] **Step 7: Rodar para ver passar**

Run: `cargo test --test tea_transitions`
Expected: PASS.

- [ ] **Step 8: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 9: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/update.rs stenust/src/ui/view.rs stenust/src/app/input.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): stage confirmed entries instead of writing them"
```

---

### Task 2: Acoes da tela de revisao no reducer

**Files:**
- Modify: `stenust/src/app/update.rs`
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `AppFlow::ReviewingBatch { selection, category }` e `Model.pending` da Task 1
- Produces:
  - `pub const REVIEW_MENU_LEN: usize = 3;` em `app::update`
  - `MenuActivate` em `ReviewingBatch`: 0 Salvar, 1 Voltar a Editar, 2 Cancelar
  - `MenuUp`/`MenuDown` circulam em `ReviewingBatch`
  - `Cancel` em `ReviewingBatch` limpa `pending` e volta ao `AddMenu`

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/tea_transitions.rs`:

```rust
fn reviewing_model() -> Model {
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
    let model = reviewing_model();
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
            category: Some(WordCategory::Noun),
        }
    );

    let model = apply(model, Message::MenuDown);
    assert_eq!(
        model.flow,
        AppFlow::ReviewingBatch {
            selection: 0,
            category: Some(WordCategory::Noun),
        }
    );
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test tea_transitions`
Expected: FAIL. `saving_writes_the_whole_batch_and_requests_a_save` falha com `assertion 'left == right' failed: left: None, right: Some(SaveDictionary)`, porque `MenuActivate` ainda nao trata `ReviewingBatch`.

- [ ] **Step 3: Implementar as tres acoes**

Em `stenust/src/app/update.rs`, acrescente a constante junto das outras:

```rust
pub const REVIEW_MENU_LEN: usize = 3;
```

No braco `Message::MenuUp`, acrescente o ramo antes do `else if model.flow == AppFlow::Browsing`:

```rust
            } else if let AppFlow::ReviewingBatch { selection, .. } = &mut model.flow {
                *selection = (*selection + REVIEW_MENU_LEN - 1) % REVIEW_MENU_LEN;
```

No braco `Message::MenuDown`, o ramo equivalente:

```rust
            } else if let AppFlow::ReviewingBatch { selection, .. } = &mut model.flow {
                *selection = (*selection + 1) % REVIEW_MENU_LEN;
```

No braco `Message::MenuActivate`, acrescente ao fim da cadeia, depois do ramo de `AddMenu`:

```rust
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
```

Troque o braco `Message::Cancel` inteiro por:

```rust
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
```

`std::mem::take` em vez de `drain(..)` porque `drain` mantem `model.pending` emprestado enquanto o corpo do laco chama `model.dictionary.insert`, e o borrow checker recusa.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test tea_transitions`
Expected: PASS.

- [ ] **Step 5: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): save, re-edit or discard the pending batch"
```

---

### Task 3: Mapeamento de teclas da revisao

**Files:**
- Modify: `stenust/src/app/input.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `AppFlow::ReviewingBatch { selection, category }` da Task 1
- Produces: `fn map_review_key(key: KeyEvent) -> Option<Message>` (privada), substituindo o ramo temporario da Task 1

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/input_mapping.rs`:

```rust
fn reviewing_model() -> Model {
    Model {
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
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
```

`AppFlow` ja esta importado nesta suite; nenhum import novo e necessario.

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test input_mapping`
Expected: FAIL. `q_does_not_quit_while_a_batch_is_pending` falha com `left: Some(Quit), right: None`, e `review_enter_activates_and_esc_cancels` falha no `Esc` com `left: Some(Quit), right: Some(Cancel)`, porque o ramo temporario da Task 1 roteia para `map_menu_key`.

- [ ] **Step 3: Implementar o mapeamento**

Em `stenust/src/app/input.rs`, troque o ramo temporario em `map_key`:

```rust
        AppFlow::ReviewingBatch { .. } => map_review_key(key),
```

E acrescente a funcao no fim do arquivo:

```rust
fn map_review_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        _ => None,
    }
}
```

Nao existe atalho de `q` aqui de proposito: nas outras telas de menu ele encerra o programa, e aqui isso descartaria um lote pendente sem o usuario perceber.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test input_mapping`
Expected: PASS.

- [ ] **Step 5: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/input.rs stenust/tests/input_mapping.rs
git commit -m "feat(input): give the review screen its own key map"
```

---

### Task 4: Tela de revisao

**Files:**
- Create: `stenust/src/ui/screens/review_batch.rs`
- Modify: `stenust/src/ui/screens/mod.rs`
- Modify: `stenust/src/ui/view.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `Model.pending`, `AppFlow::ReviewingBatch { selection, category }`, `entry::quote(&str) -> String`, `Menu::new(&[MenuItem], usize, &Theme)`, `MenuItem::new(impl Into<String>, Option<String>)`
- Produces: `pub fn render(model: &Model, theme: &Theme, frame: &mut Frame)` e `pub fn menu_items() -> Vec<MenuItem>` em `ui::screens::review_batch`

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/ui_widgets.rs`:

```rust
fn render_review_screen(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::review_batch::render(model, &theme, f))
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

fn review_model(pending: Vec<stenust::domain::entry::Entry>) -> Model {
    Model {
        pending,
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
        },
        ..Model::default()
    }
}

#[test]
fn review_screen_lists_the_pending_entries_and_the_actions() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let rows = render_review_screen(&model, 70, 14);
    let screen = rows.join("\n");

    assert!(screen.contains(r#""KAT": "gato""#), "screen = {screen:?}");
    assert!(screen.contains("salvar"), "screen = {screen:?}");
    assert!(screen.contains("voltar a editar"), "screen = {screen:?}");
    assert!(screen.contains("cancelar"), "screen = {screen:?}");
}

#[test]
fn review_screen_header_uses_the_singular_for_one_entry() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("1 entrada a salvar"), "screen = {screen:?}");
    assert!(!screen.contains("1 entradas"), "screen = {screen:?}");
}

#[test]
fn review_screen_header_uses_the_plural_for_several_entries() {
    let model = review_model(vec![
        stenust::domain::entry::Entry::new("KAT", "gato"),
        stenust::domain::entry::Entry::new("KATS", "gatos"),
    ]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("2 entradas a salvar"), "screen = {screen:?}");
}

#[test]
fn review_screen_names_the_target_dictionary() {
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.dictionary = Dictionary::open(std::path::Path::new("alvo.json")).unwrap();

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("alvo.json"), "screen = {screen:?}");
}

#[test]
fn review_screen_marks_the_selected_action() {
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.flow = AppFlow::ReviewingBatch {
        selection: 1,
        category: None,
    };

    let rows = render_review_screen(&model, 70, 14);
    let marked: Vec<&String> = rows
        .iter()
        .filter(|row| row.trim_start().starts_with('>'))
        .collect();

    assert_eq!(marked.len(), 1, "rows = {rows:?}");
    assert!(marked[0].contains("voltar a editar"), "rows = {rows:?}");
}

#[test]
fn review_screen_shows_the_navigation_hint() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("<Esc>"), "screen = {screen:?}");
    assert!(screen.contains("<Enter>"), "screen = {screen:?}");
}

#[test]
fn review_screen_has_no_title_banner() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(!screen.contains("███████╗"), "screen = {screen:?}");
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test ui_widgets`
Expected: FAIL na compilacao, com `could not find 'review_batch' in 'screens'`.

- [ ] **Step 3: Criar a tela**

Crie `stenust/src/ui/screens/review_batch.rs`:

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::domain::entry::quote;
use crate::ui::theme::Theme;
use crate::ui::widgets::menu::{Menu, MenuItem};

const INDENT: u16 = 3;
const HINT: &str = "Salvar: <Enter>   Navegar: <setas>   Cancelar: <Esc>";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let selection = match model.flow {
        AppFlow::ReviewingBatch { selection, .. } => selection,
        _ => return,
    };

    let [
        _top_pad,
        header_area,
        _header_gap,
        list_area,
        _list_gap,
        menu_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(
        Paragraph::new(Line::styled(header(model), theme.description)),
        indent(header_area),
    );

    let lines: Vec<Line> = model
        .pending
        .iter()
        .map(|entry| {
            Line::from(vec![
                Span::styled(quote(&entry.steno), theme.selected),
                Span::styled(": ", theme.description),
                Span::styled(quote(&entry.translation), theme.normal),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), indent(list_area));

    let items = menu_items();
    frame.render_widget(Menu::new(&items, selection, theme), indent(menu_area));

    frame.render_widget(
        Paragraph::new(Line::styled(HINT, theme.link)),
        indent(hint_area),
    );
}

pub fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("salvar", Some("grava o lote no dicionario".into())),
        MenuItem::new("voltar a editar", None),
        MenuItem::new("cancelar", None),
    ]
}

fn header(model: &Model) -> String {
    let count = model.pending.len();
    let noun = if count == 1 { "entrada" } else { "entradas" };
    match model.dictionary.path() {
        Some(path) => format!("{count} {noun} a salvar em {}:", path.display()),
        None => format!("{count} {noun} a salvar:"),
    }
}

fn indent(area: Rect) -> Rect {
    let [_left, inner] =
        Layout::horizontal([Constraint::Length(INDENT), Constraint::Min(0)]).areas(area);
    inner
}
```

- [ ] **Step 4: Exportar e ligar na view**

Em `stenust/src/ui/screens/mod.rs`:

```rust
pub mod add_entry;
pub mod add_menu;
pub mod main_menu;
pub mod review_batch;
pub mod search;
```

Em `stenust/src/ui/view.rs`, troque o import e o ramo temporario da Task 1:

```rust
use crate::ui::screens::{add_entry, add_menu, main_menu, review_batch, search};
```

```rust
        AppFlow::ReviewingBatch { .. } => review_batch::render(model, &theme, frame),
```

- [ ] **Step 5: Rodar para ver passar**

Run: `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Suite inteira e lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 7: Verificacao manual na TUI**

Testes de render nao pegam erro de layout nem de roteamento de tecla. Rode o app contra um dicionario descartavel, **nunca** contra o dicionario real do usuario:

Run: `cargo run -- /tmp/stenust-manual.json`

Confirme, um a um:

1. Menu principal, `adicionar`, `substantivo` abre a tela de entrada como antes.
2. Digitar `KAT` e `gato` e apertar Enter abre a tela de revisao, e **nao** volta ao menu.
3. A revisao mostra `1 entrada a salvar em /tmp/stenust-manual.json:` e a linha `"KAT": "gato"`.
4. As setas circulam entre salvar, voltar a editar e cancelar, e o `>` acompanha.
5. `voltar a editar` devolve `KAT` e `gato` aos campos, ja preenchidos.
6. Confirmar de novo mostra **uma** entrada na revisao, nao duas.
7. `cancelar` volta ao menu de adicao; o arquivo `/tmp/stenust-manual.json` continua sem a entrada.
8. Repetir e escolher `salvar` grava; confirme abrindo o arquivo.
9. Apertar `q` na tela de revisao **nao** fecha o programa.
10. `Esc` na revisao descarta o lote e volta ao menu de adicao.

Se qualquer item falhar, pare e relate antes de commitar.

- [ ] **Step 8: Commit**

```bash
git add stenust/src/ui/screens/review_batch.rs stenust/src/ui/screens/mod.rs stenust/src/ui/view.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add the batch review screen"
```

---

## Verificacao final

- [ ] **Suite completa e limpa**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: verde, com 12 testes ainda `#[ignore]` (5 `conjugation`, 4 `pluralization`, 3 `steno_representation`), inalterados por esta fatia.

- [ ] **Confirmar que so o Salvar escreve**

Run: `grep -n "SaveDictionary" stenust/src/app/update.rs`
Expected: uma unica ocorrencia, dentro do ramo `selection: 0` de `ReviewingBatch` em `MenuActivate`.

- [ ] **Confirmar que os matches seguem exaustivos**

Run: `grep -n "_ =>" stenust/src/ui/view.rs`
Expected: nenhuma ocorrencia. Em `stenust/src/app/input.rs` os `_ => None` restantes sao dos matches de `KeyCode`, onde exaustividade nao se aplica; o match sobre `AppFlow` em `map_key` nao pode ter coringa.
