# Add-Entry Flow TUI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the entry of the add flow - the `add_menu` category step and the base `add` screen (esteno/palavra inputs with reactive conflict) - plus the reusable `TextInput` widget the later screens will share.

**Architecture:** TEA/FSM. New flow `AddMenu { selection }` between `Browsing` and `AddingEntry`. A pure `TextInput` value type (value + cursor) holds editable text; `AddEntryState` carries two of them plus the focused field. Keys map per-flow in `app::input`. Screens read `&Model` and render; the `add_entry` screen computes the conflict live via `detect_conflict` and places the terminal cursor.

**Tech Stack:** Rust 2024, ratatui 0.30, crossterm 0.29. Widget tests via `ratatui::backend::TestBackend`.

## Global Constraints

- **Cargo** runs from `stenust/`. **Git** runs from repo root `C:\Users\gabri\repos\stenust`.
- Rust edition 2024, ratatui `0.30.0`, crossterm `0.29.0`. No new dependencies.
- **No em-dash** in code or comments. Self-explanatory code, no redundant comments.
- **Conventional Commits** (a commit-msg hook validates). **Never** add `Co-Authored-By` or any Claude/assistant trailer. **Never** `git add` `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/`, `.remember/`, `.superpowers/`.
- **Borderless** screen layout except the input fields, which use a rounded `Block` border whose color signals state.
- **API:** `Layout::vertical([..]).areas(area)` returns `[Rect; N]`; `Buffer::cell((x,y)) -> Option<&Cell>`; `Cell` exposes `fg` field and `symbol()` getter; `Style.fg` is `Option<Color>`; `Frame::set_cursor_position((u16,u16))`; `Span::raw(s).width()` gives unicode display width.
- **Test scope:** keep green `tea_transitions`, `conflict_detection`, `input_mapping`, `text_input`, `ui_widgets`. The engine suites `conjugation`, `pluralization`, `search`, `steno_representation`, `dictionary_io` stay RED on purpose - verify with `--test` targets, never bare `cargo test`.
- **Naming:** avoid `update`/`setup`/`install`/`patch` in binary/test artifact names (Windows OS error 740). Rust `fn`/module names are unaffected.

---

## File Structure

| File | Responsibility | Action |
|------|----------------|--------|
| `stenust/src/app/text_input.rs` | `TextInput` state + `EditOp` (pure edit logic) | Create |
| `stenust/src/app/mod.rs` | register `text_input` | Modify |
| `stenust/src/app/model.rs` | `AddField`, `AddEntryState` (TextInput fields), `AppFlow::AddMenu` | Modify |
| `stenust/src/app/message.rs` | `EditInput(EditOp)`, `ToggleField` | Modify |
| `stenust/src/app/update.rs` | add_menu nav/activate, editing, conflict-blocking confirm | Modify |
| `stenust/src/app/input.rs` | per-flow key mapping | Modify |
| `stenust/src/ui/theme.rs` | `conflict` color | Modify |
| `stenust/src/ui/widgets/text_input.rs` | input widget + `InputVisual` + `cursor_position` | Create |
| `stenust/src/ui/widgets/mod.rs` | register `text_input` | Modify |
| `stenust/src/ui/screens/add_menu.rs` | category picker screen | Create |
| `stenust/src/ui/screens/add_entry.rs` | base input screen + reactive conflict | Create |
| `stenust/src/ui/screens/mod.rs` | register `add_menu`, `add_entry` | Modify |
| `stenust/src/ui/view.rs` | dispatch `AddMenu` + `AddingEntry` | Modify |
| `stenust/tests/text_input.rs` | `TextInput` unit tests | Create |
| `stenust/tests/tea_transitions.rs` | evolve + add reducer tests | Modify |
| `stenust/tests/input_mapping.rs` | add_menu + entry key tests | Modify |
| `stenust/tests/ui_widgets.rs` | widget + screen render tests | Modify |

`stenust/src/main.rs` needs **no change**: the loop already delegates to `map_key`, `update`, and `view`.

---

### Task 1: TextInput state + EditOp

**Files:**
- Create: `stenust/src/app/text_input.rs`
- Modify: `stenust/src/app/mod.rs`
- Test: `stenust/tests/text_input.rs`

**Interfaces:**
- Produces:
  - `stenust::app::text_input::EditOp` (enum: `Insert(char)`, `Backspace`, `Delete`, `Left`, `Right`, `Home`, `End`; derives `Debug, Clone, PartialEq, Eq`).
  - `stenust::app::text_input::TextInput` (`Debug, Clone, PartialEq, Eq, Default`) with `new(impl Into<String>)`, `value() -> &str`, `cursor() -> usize`, `char_count() -> usize`, `cursor_byte() -> usize`, `apply(&mut self, EditOp)`.

- [ ] **Step 1: Write the failing tests (`tests/text_input.rs`)**

```rust
use stenust::app::text_input::{EditOp, TextInput};

#[test]
fn insert_appends_and_advances_cursor() {
    let mut input = TextInput::default();
    for c in "gato".chars() {
        input.apply(EditOp::Insert(c));
    }
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 4);
}

#[test]
fn insert_at_cursor_in_the_middle() {
    let mut input = TextInput::new("gao");
    input.apply(EditOp::Home);
    input.apply(EditOp::Right);
    input.apply(EditOp::Right);
    input.apply(EditOp::Insert('t'));
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 3);
}

#[test]
fn backspace_removes_char_before_cursor() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Backspace);
    assert_eq!(input.value(), "gat");
    assert_eq!(input.cursor(), 3);
}

#[test]
fn backspace_at_start_is_a_noop() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Home);
    input.apply(EditOp::Backspace);
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 0);
}

#[test]
fn delete_removes_char_at_cursor() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Home);
    input.apply(EditOp::Delete);
    assert_eq!(input.value(), "ato");
    assert_eq!(input.cursor(), 0);
}

#[test]
fn cursor_moves_respect_bounds() {
    let mut input = TextInput::new("oi");
    input.apply(EditOp::Right);
    assert_eq!(input.cursor(), 2);
    input.apply(EditOp::Home);
    input.apply(EditOp::Left);
    assert_eq!(input.cursor(), 0);
    input.apply(EditOp::End);
    assert_eq!(input.cursor(), 2);
}

#[test]
fn cursor_byte_handles_multibyte_chars() {
    let mut input = TextInput::new("ç");
    assert_eq!(input.char_count(), 1);
    assert_eq!(input.cursor(), 1);
    assert_eq!(input.cursor_byte(), 2);
    input.apply(EditOp::Insert('a'));
    assert_eq!(input.value(), "ça");
    assert_eq!(input.cursor(), 2);
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run (from `stenust/`): `cargo test --test text_input`
Expected: compile error (`stenust::app::text_input` does not exist).

- [ ] **Step 3: Register the module (`stenust/src/app/mod.rs`)**

```rust
pub mod input;
pub mod message;
pub mod model;
pub mod text_input;
pub mod update;
```

- [ ] **Step 4: Implement `TextInput` (`stenust/src/app/text_input.rs`)**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditOp {
    Insert(char),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextInput {
    value: String,
    cursor: usize,
}

impl TextInput {
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        let cursor = value.chars().count();
        Self { value, cursor }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn char_count(&self) -> usize {
        self.value.chars().count()
    }

    pub fn cursor_byte(&self) -> usize {
        self.value
            .char_indices()
            .nth(self.cursor)
            .map(|(byte, _)| byte)
            .unwrap_or(self.value.len())
    }

    pub fn apply(&mut self, op: EditOp) {
        match op {
            EditOp::Insert(c) => self.insert(c),
            EditOp::Backspace => self.backspace(),
            EditOp::Delete => self.delete(),
            EditOp::Left => self.cursor = self.cursor.saturating_sub(1),
            EditOp::Right => self.cursor = (self.cursor + 1).min(self.char_count()),
            EditOp::Home => self.cursor = 0,
            EditOp::End => self.cursor = self.char_count(),
        }
    }

    fn insert(&mut self, c: char) {
        let byte = self.cursor_byte();
        self.value.insert(byte, c);
        self.cursor += 1;
    }

    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let byte = self.cursor_byte();
        self.value.remove(byte);
    }

    fn delete(&mut self) {
        if self.cursor >= self.char_count() {
            return;
        }
        let byte = self.cursor_byte();
        self.value.remove(byte);
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run (from `stenust/`): `cargo test --test text_input`
Expected: PASS (7 tests).

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/mod.rs stenust/src/app/text_input.rs stenust/tests/text_input.rs
git commit -m "feat(app): add TextInput editable field state"
```

---

### Task 2: add_menu flow + navigation

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/update.rs`
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `WordCategory`, `AddEntryState`, `AppFlow`, `Model`, `RunningState`.
- Produces:
  - `AppFlow::AddMenu { selection: usize }` variant.
  - `update`: `StartAddEntry` -> `AddMenu { selection: 0 }`; main-menu `MenuActivate` index 0 -> `AddMenu`; `AddMenu` handled by `MenuUp`/`MenuDown`/`MenuActivate`; `Cancel` from `AddingEntry` -> `AddMenu`.
  - `pub const ADD_MENU_LEN: usize = 4;` in `update.rs`.

This task keeps `AddEntryState.steno`/`translation` as `String` (TextInput arrives in Task 3).

- [ ] **Step 1: Evolve and add the reducer tests (`tests/tea_transitions.rs`)**

Replace these existing tests with the versions below (the add flow now routes through `AddMenu`):

`activating_adicionar_enters_the_add_flow`:
```rust
#[test]
fn activating_adicionar_enters_the_add_flow() {
    let model = update(Model::default(), Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}
```

`start_add_entry_transitions_into_the_adding_flow` (rename to):
```rust
#[test]
fn start_add_entry_opens_the_add_menu() {
    let model = update(Model::default(), Message::StartAddEntry);
    assert!(matches!(model.flow, AppFlow::AddMenu { .. }));
}
```

`selecting_the_verb_category_is_recorded`:
```rust
#[test]
fn selecting_the_verb_category_is_recorded() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.category, Some(WordCategory::Verb)),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}
```

`typing_steno_updates_the_add_entry_state` (navigate into AddingEntry first):
```rust
#[test]
fn typing_steno_updates_the_add_entry_state() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    let model = update(model, Message::InputSteno("KAT".to_string()));
    match model.flow {
        AppFlow::AddingEntry(state) => assert_eq!(state.steno, "KAT"),
        other => panic!("expected AddingEntry, got {other:?}"),
    }
}
```

Add these new tests:
```rust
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
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test tea_transitions`
Expected: compile/assert failures (`AppFlow::AddMenu` missing; old behavior).

- [ ] **Step 3: Add the `AddMenu` variant (`stenust/src/app/model.rs`)**

In `enum AppFlow`, add `AddMenu`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AppFlow {
    #[default]
    Browsing,
    AddMenu { selection: usize },
    AddingEntry(AddEntryState),
    ResolvingConflict,
    Searching,
}
```

- [ ] **Step 4: Implement add_menu routing in the reducer (`stenust/src/app/update.rs`)**

Add the `WordCategory` import at the top:
```rust
use crate::domain::entry::WordCategory;
```
Add the constant next to `MENU_LEN`:
```rust
pub const ADD_MENU_LEN: usize = 4;
```
Change `StartAddEntry`:
```rust
        Message::StartAddEntry => model.flow = AppFlow::AddMenu { selection: 0 },
```
Replace the `MenuUp`, `MenuDown`, `MenuActivate`, and `Cancel` arms with:
```rust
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
```
Replace the `Cancel` arm:
```rust
        Message::Cancel => {
            model.flow = match model.flow {
                AppFlow::AddingEntry(_) => AppFlow::AddMenu { selection: 0 },
                _ => AppFlow::Browsing,
            };
        }
```

- [ ] **Step 5: Run to verify pass**

Run (from `stenust/`): `cargo test --test tea_transitions`
Expected: PASS (all evolved + new + untouched tests).

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): add add_menu category step to the add flow"
```

---

### Task 3: TextInput fields, editing, and conflict-blocking confirm

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/message.rs`
- Modify: `stenust/src/app/update.rs`
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `TextInput`, `EditOp` (Task 1).
- Produces:
  - `AddField` enum (`#[default] Steno`, `Translation`) in `model.rs`.
  - `AddEntryState { steno: TextInput, translation: TextInput, category: Option<WordCategory>, focused: AddField, flexao_index: usize }`.
  - `Message::EditInput(EditOp)`, `Message::ToggleField`.
  - `update`: `EditInput`/`ToggleField` act on the focused field; `InputSteno`/`InputTranslation` set a `TextInput`; `ConfirmEntry` blocks on conflict, otherwise inserts and returns to `AddMenu`.

- [ ] **Step 1: Evolve and add reducer tests (`tests/tea_transitions.rs`)**

Add the import at the top (next to the others):
```rust
use stenust::app::text_input::TextInput;
```

`typing_steno_updates_the_add_entry_state` - change the assertion to read the value:
```rust
        AppFlow::AddingEntry(state) => assert_eq!(state.steno.value(), "KAT"),
```

`confirm_entry_inserts_into_the_dictionary` - build fields as `TextInput`:
```rust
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
```

`confirm_entry_runs_reactive_conflict_detection` - build fields as `TextInput`:
```rust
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
```

Add these new tests:
```rust
#[test]
fn edit_input_types_into_the_focused_field() {
    let model = update(Model::default(), Message::StartAddEntry);
    let model = update(model, Message::MenuActivate);
    let model = update(model, Message::EditInput(stenust::app::text_input::EditOp::Insert('K')));
    let model = update(model, Message::EditInput(stenust::app::text_input::EditOp::Insert('A')));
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
    let model = update(model, Message::EditInput(stenust::app::text_input::EditOp::Insert('x')));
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
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test tea_transitions`
Expected: compile errors (`TextInput` fields, `EditInput`, `ToggleField`, `AddField` missing).

- [ ] **Step 3: Update the model (`stenust/src/app/model.rs`)**

Add the import:
```rust
use crate::app::text_input::TextInput;
```
Add the field-focus enum and rebuild `AddEntryState`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AddField {
    #[default]
    Steno,
    Translation,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddEntryState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub category: Option<WordCategory>,
    pub focused: AddField,
    pub flexao_index: usize,
}
```

- [ ] **Step 4: Add the messages (`stenust/src/app/message.rs`)**

Add the import and the two variants:
```rust
use crate::app::text_input::EditOp;
```
```rust
    EditInput(EditOp),
    ToggleField,
```

- [ ] **Step 5: Update the reducer (`stenust/src/app/update.rs`)**

Add imports:
```rust
use crate::app::model::AddField;
use crate::app::text_input::TextInput;
```
Replace `InputSteno` and `InputTranslation`:
```rust
        Message::InputSteno(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.steno = TextInput::new(value);
            }
        }
        Message::InputTranslation(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.translation = TextInput::new(value);
            }
        }
```
Add the two new arms (anywhere among the arms, e.g. after `SelectCategory`):
```rust
        Message::EditInput(op) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                }
            }
        }
        Message::ToggleField => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.focused = match state.focused {
                    AddField::Steno => AddField::Translation,
                    AddField::Translation => AddField::Steno,
                };
            }
        }
```
Replace the `ConfirmEntry` arm:
```rust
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
                match detect_conflict(&model.dictionary, &steno, &translation) {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None => {
                        model.conflicts.clear();
                        model.dictionary.insert(steno, translation);
                        model.flow = AppFlow::AddMenu { selection: 0 };
                    }
                }
            }
        }
```

- [ ] **Step 6: Run to verify pass**

Run (from `stenust/`): `cargo test --test tea_transitions --test conflict_detection`
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/message.rs stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): edit fields with TextInput and block confirm on conflict"
```

---

### Task 4: per-flow key mapping

**Files:**
- Modify: `stenust/src/app/input.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `Message`, `Model`, `AppFlow`, `EditOp`.
- Produces: `map_key` dispatching per `model.flow` (Browsing/AddMenu/AddingEntry).

- [ ] **Step 1: Add the new tests (`tests/input_mapping.rs`)**

Add imports at the top (the file already imports `KeyCode`, `KeyEvent`, `map_key`, `Message`, `Model`):
```rust
use stenust::app::model::{AddEntryState, AppFlow};
use stenust::app::text_input::EditOp;
```
Append:
```rust
#[test]
fn add_menu_keys_navigate_and_cancel() {
    let model = Model {
        flow: AppFlow::AddMenu { selection: 0 },
        ..Model::default()
    };
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(map_key(&model, key(KeyCode::Enter)), Some(Message::MenuActivate));
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
    assert_eq!(map_key(&model, key(KeyCode::Char('q'))), Some(Message::Quit));
}

#[test]
fn add_entry_treats_q_as_a_typed_character() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::EditInput(EditOp::Insert('q')))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('a'))),
        Some(Message::EditInput(EditOp::Insert('a')))
    );
}

#[test]
fn add_entry_maps_editing_keys() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Backspace)),
        Some(Message::EditInput(EditOp::Backspace))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Left)),
        Some(Message::EditInput(EditOp::Left))
    );
    assert_eq!(map_key(&model, key(KeyCode::Tab)), Some(Message::ToggleField));
    assert_eq!(map_key(&model, key(KeyCode::Enter)), Some(Message::ConfirmEntry));
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test input_mapping`
Expected: assertion failures (q maps to Quit; AddMenu/AddingEntry unhandled).

- [ ] **Step 3: Rewrite `map_key` (`stenust/src/app/input.rs`)**

```rust
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::message::Message;
use crate::app::model::{AppFlow, Model};
use crate::app::text_input::EditOp;

pub fn map_key(model: &Model, key: KeyEvent) -> Option<Message> {
    match model.flow {
        AppFlow::AddMenu { .. } => map_add_menu_key(key),
        AppFlow::AddingEntry(_) => map_add_entry_key(key),
        _ => map_menu_key(key),
    }
}

fn map_menu_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Message::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        _ => None,
    }
}

fn map_add_menu_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Char('q') => Some(Message::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        _ => None,
    }
}

fn map_add_entry_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::ConfirmEntry),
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

- [ ] **Step 4: Run to verify pass**

Run (from `stenust/`): `cargo test --test input_mapping`
Expected: PASS (existing Browsing tests + new ones).

- [ ] **Step 5: Commit**

```bash
git add stenust/src/app/input.rs stenust/tests/input_mapping.rs
git commit -m "feat(app): map keys for add_menu and entry editing"
```

---

### Task 5: TextInput widget + conflict color

**Files:**
- Modify: `stenust/src/ui/theme.rs`
- Create: `stenust/src/ui/widgets/text_input.rs`
- Modify: `stenust/src/ui/widgets/mod.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `Theme`, `app::text_input::TextInput`.
- Produces:
  - `Theme.conflict: Style`.
  - `stenust::ui::widgets::text_input::InputVisual` (enum `Idle`, `Focused`, `Conflict`).
  - `stenust::ui::widgets::text_input::TextInput<'a>` (impl `Widget`), `new(&app TextInput, label: &str, InputVisual, &Theme)`.
  - `stenust::ui::widgets::text_input::cursor_position(area: Rect, state: &app TextInput) -> (u16, u16)`.

- [ ] **Step 1: Add the widget test (`tests/ui_widgets.rs`)**

Add imports at the top (the file already imports `Terminal`, `TestBackend`, `Theme`):
```rust
use stenust::app::text_input::TextInput as TextInputState;
use stenust::ui::widgets::text_input::{InputVisual, TextInput};
```
Append:
```rust
#[test]
fn text_input_border_color_reflects_visual_state() {
    let theme = Theme::default();
    let state = TextInputState::new("hi");
    let backend = TestBackend::new(20, 3);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(
                TextInput::new(&state, "esteno", InputVisual::Conflict, &theme),
                area,
            );
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.conflict.fg.unwrap());
    let row1: String = (0..20)
        .map(|x| buf.cell((x, 1)).unwrap().symbol().to_string())
        .collect();
    assert!(row1.contains("hi"));
}
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: compile error (`theme.conflict` / widget missing).

- [ ] **Step 3: Add the conflict color (`stenust/src/ui/theme.rs`)**

Add the field to `struct Theme`:
```rust
    pub conflict: Style,
```
And to `Default::default()` (alongside the other styles):
```rust
            conflict: Style::new().fg(Color::Rgb(248, 113, 107)),
```

- [ ] **Step 4: Register and implement the widget**

`stenust/src/ui/widgets/mod.rs`:
```rust
pub mod footer;
pub mod menu;
pub mod text_input;
pub mod title_banner;
```

`stenust/src/ui/widgets/text_input.rs`:
```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Span;
use ratatui::widgets::{Block, BorderType, Paragraph, Widget};

use crate::app::text_input::TextInput as TextInputState;
use crate::ui::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputVisual {
    Idle,
    Focused,
    Conflict,
}

pub struct TextInput<'a> {
    state: &'a TextInputState,
    label: &'a str,
    visual: InputVisual,
    theme: &'a Theme,
}

impl<'a> TextInput<'a> {
    pub fn new(
        state: &'a TextInputState,
        label: &'a str,
        visual: InputVisual,
        theme: &'a Theme,
    ) -> Self {
        Self {
            state,
            label,
            visual,
            theme,
        }
    }
}

impl Widget for TextInput<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border_style = match self.visual {
            InputVisual::Idle => self.theme.normal,
            InputVisual::Focused => self.theme.selected,
            InputVisual::Conflict => self.theme.conflict,
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(self.label);
        Paragraph::new(self.state.value())
            .block(block)
            .render(area, buf);
    }
}

pub fn cursor_position(area: Rect, state: &TextInputState) -> (u16, u16) {
    let prefix = &state.value()[..state.cursor_byte()];
    let width = Span::raw(prefix).width() as u16;
    (area.x + 1 + width, area.y + 1)
}
```

- [ ] **Step 5: Run to verify pass**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/ui/theme.rs stenust/src/ui/widgets/mod.rs stenust/src/ui/widgets/text_input.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add text input widget"
```

---

### Task 6: add_menu screen + dispatch

**Files:**
- Create: `stenust/src/ui/screens/add_menu.rs`
- Modify: `stenust/src/ui/screens/mod.rs`
- Modify: `stenust/src/ui/view.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `AppFlow`, `Model`, `Theme`, `TitleBanner`, `Menu`, `MenuItem`, `Footer`, `ADD_MENU_LEN`.
- Produces: `stenust::ui::screens::add_menu::render(&Model, &Theme, &mut Frame)` and `menu_items()`.

- [ ] **Step 1: Add the tests (`tests/ui_widgets.rs`)**

Change the existing model import line:
```rust
use stenust::app::model::{AppFlow, Model};
```
Append:
```rust
#[test]
fn add_menu_screen_shows_category_options() {
    let model = Model {
        flow: AppFlow::AddMenu { selection: 0 },
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_menu::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(dump.contains("> verbo"));
    assert!(dump.contains("adicione incrementalmente flexoes verbais"));
    assert!(dump.contains("substantivo"));
}

#[test]
fn add_menu_item_count_matches_reducer_length() {
    assert_eq!(
        stenust::ui::screens::add_menu::menu_items().len(),
        stenust::app::update::ADD_MENU_LEN
    );
}
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: compile error (`add_menu` missing).

- [ ] **Step 3: Create the screen (`stenust/src/ui/screens/add_menu.rs`)**

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use crate::app::model::{AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::footer::Footer;
use crate::ui::widgets::menu::{Menu, MenuItem};
use crate::ui::widgets::title_banner::TitleBanner;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let selection = match model.flow {
        AppFlow::AddMenu { selection } => selection,
        _ => 0,
    };

    let [title_area, _top_gap, menu_area, _bottom_gap, footer_area] = Layout::vertical([
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);

    let items = menu_items();
    let [_indent, menu_inner] =
        Layout::horizontal([Constraint::Length(6), Constraint::Min(0)]).areas(menu_area);
    frame.render_widget(Menu::new(&items, selection, theme), menu_inner);

    frame.render_widget(Footer::new(theme), footer_area);
}

pub fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            "verbo",
            Some("adicione incrementalmente flexoes verbais".into()),
        ),
        MenuItem::new("substantivo", None),
        MenuItem::new("voltar", None),
        MenuItem::new("sair", None),
    ]
}
```

- [ ] **Step 4: Register and dispatch**

`stenust/src/ui/screens/mod.rs`:
```rust
pub mod add_menu;
pub mod main_menu;
```

`stenust/src/ui/view.rs` - add the `AddMenu` arm and import:
```rust
use crate::ui::screens::{add_menu, main_menu};
```
```rust
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        AppFlow::AddMenu { .. } => add_menu::render(model, &theme, frame),
        _ => placeholder(frame),
    }
```

- [ ] **Step 5: Run to verify pass**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/ui/screens/mod.rs stenust/src/ui/screens/add_menu.rs stenust/src/ui/view.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): render add_menu screen"
```

---

### Task 7: add_entry screen with reactive conflict

**Files:**
- Create: `stenust/src/ui/screens/add_entry.rs`
- Modify: `stenust/src/ui/screens/mod.rs`
- Modify: `stenust/src/ui/view.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `AddEntryState`, `AddField`, `AppFlow`, `Model`, `detect_conflict`, `Theme`, `TitleBanner`, `TextInput` widget + `InputVisual` + `cursor_position`.
- Produces: `stenust::ui::screens::add_entry::render(&Model, &Theme, &mut Frame)`.

- [ ] **Step 1: Add the tests (`tests/ui_widgets.rs`)**

Add imports at the top:
```rust
use stenust::app::model::{AddEntryState, AddField};
use stenust::app::text_input::TextInput as AppTextInput;
use stenust::domain::dictionary::Dictionary;
```
Append:
```rust
#[test]
fn add_entry_shows_reactive_conflict() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");
    let model = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("KAT"),
            ..Default::default()
        }),
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_entry::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(dump.contains("esteno"));
    assert!(dump.contains("palavra"));
    assert!(dump.contains("(conflitando...)"));
    assert!(dump.contains("gato"));
}

#[test]
fn add_entry_without_conflict_has_no_warning() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("KAT"),
            translation: AppTextInput::new("gato"),
            focused: AddField::Steno,
            ..Default::default()
        }),
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_entry::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!dump.contains("conflitando"));
}
```

- [ ] **Step 2: Run to verify failure**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: compile error (`add_entry` missing).

- [ ] **Step 3: Create the screen (`stenust/src/ui/screens/add_entry.rs`)**

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::domain::conflict::detect_conflict;
use crate::ui::theme::Theme;
use crate::ui::widgets::text_input::{cursor_position, InputVisual, TextInput};
use crate::ui::widgets::title_banner::TitleBanner;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::AddingEntry(state) => state,
        _ => return,
    };

    let [title_area, _gap, warn_area, fields_area, hint_area] = Layout::vertical([
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);

    let conflict = detect_conflict(
        &model.dictionary,
        state.steno.value(),
        state.translation.value(),
    );

    if let Some(ref c) = conflict {
        let line = Line::styled(
            format!("{} = {} (conflitando...)", c.steno, c.existing_translation),
            theme.conflict,
        );
        frame.render_widget(Paragraph::new(line), warn_area);
    }

    let [steno_area, palavra_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(fields_area);

    let steno_visual = if conflict.is_some() {
        InputVisual::Conflict
    } else if state.focused == AddField::Steno {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };
    let palavra_visual = if state.focused == AddField::Translation {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };

    frame.render_widget(
        TextInput::new(&state.steno, "esteno", steno_visual, theme),
        steno_area,
    );
    frame.render_widget(
        TextInput::new(&state.translation, "palavra", palavra_visual, theme),
        palavra_area,
    );

    frame.render_widget(
        Paragraph::new(Line::styled("Abortar: <Esc>", theme.link)),
        hint_area,
    );

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(palavra_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}
```

- [ ] **Step 4: Register and dispatch**

`stenust/src/ui/screens/mod.rs`:
```rust
pub mod add_entry;
pub mod add_menu;
pub mod main_menu;
```

`stenust/src/ui/view.rs` - add the `AddingEntry` arm and import:
```rust
use crate::ui::screens::{add_entry, add_menu, main_menu};
```
```rust
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        AppFlow::AddMenu { .. } => add_menu::render(model, &theme, frame),
        AppFlow::AddingEntry(_) => add_entry::render(model, &theme, frame),
        _ => placeholder(frame),
    }
```

- [ ] **Step 5: Run to verify pass**

Run (from `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/ui/screens/mod.rs stenust/src/ui/screens/add_entry.rs stenust/src/ui/view.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): render add entry screen with reactive conflict"
```

---

### Task 8: verification gate

**Files:** none expected (verification only; commit only if clippy/fmt require edits).

- [ ] **Step 1: Format**

Run (from `stenust/`): `cargo fmt`
Expected: no changes (or apply them).

- [ ] **Step 2: In-scope tests**

Run (from `stenust/`):
`cargo test --test tea_transitions --test conflict_detection --test input_mapping --test text_input --test ui_widgets`
Expected: all PASS.

- [ ] **Step 3: Lint strictly**

Run (from `stenust/`): `cargo clippy --all-targets -- -D warnings`
Expected: zero warnings. If any appear, fix them minimally and stage the touched files.

- [ ] **Step 4: Manual visual check (human)**

Run (from `stenust/`): `cargo run`
Expected: `adicionar` opens add_menu; `verbo`/`substantivo` open the base input screen; typing into esteno/palavra works with a visible cursor; `Tab` toggles; typing an already-used steno shows the red border + "(conflitando...)" and `Enter` is blocked; `Esc` goes back; a non-conflicting `Enter` inserts and returns to add_menu. (Controller defers this to the user; do not run the blocking TUI from an agent.)

- [ ] **Step 5: Commit (only if Step 1 or 3 changed files)**

```bash
git add -A -- stenust/src stenust/tests
git commit -m "chore: tidy add-entry slice after clippy and fmt"
```

---

## Self-Review

**Spec coverage:**
- `TextInput` state + ops -> Task 1. `add_menu` flow + nav -> Task 2. TextInput fields + editing + conflict-blocking confirm -> Task 3. Per-flow key mapping (q-as-char fix) -> Task 4. `Theme.conflict` + TextInput widget + cursor -> Task 5. `add_menu` screen + dispatch -> Task 6. `add_entry` screen + reactive conflict + cursor placement -> Task 7. Verification (clippy/fmt/tests/manual) -> Task 8.
- Spec section 3 (FSM) -> Tasks 2,3. Section 4.1 (TextInput state) -> Task 1; 4.2 (widget) -> Task 5; 4.3 (add_menu) -> Task 6; 4.4 (add_entry + reactive conflict) -> Task 7. Section 5 (TEA changes) -> Tasks 2,3,4,5,6,7. Section 6 (existing-test evolution) -> Tasks 2,3 (each lists exact edits). Section 7 (new tests) -> every task. Section 8 (acceptance) -> Task 8.

**Placeholder scan:** no TBD/TODO; every code step shows complete code; commands carry expected output.

**Type consistency:** `TextInput::{new,value,cursor,char_count,cursor_byte,apply}` and `EditOp` used identically across Tasks 1/3/4/5/7. `AddEntryState` field set (`steno`/`translation`: `TextInput`, `category`, `focused: AddField`, `flexao_index`) consistent between Task 3 definition and Tasks 4/7 use. `AppFlow::AddMenu { selection }` consistent (Tasks 2/4/6). `ADD_MENU_LEN` defined in Task 2, guarded in Task 6. Widget `TextInput::new(state, label, visual, theme)` and `cursor_position(area, state)` match between Task 5 and Task 7. `Theme.conflict` defined Task 5, used Tasks 5/7.

**Note on borrow patterns:** `MenuActivate`/`MenuUp`/`MenuDown` use `if let .. = &mut model.flow { } else if model.flow == .. { }` and `if let AppFlow::AddMenu { selection } = model.flow` (copies the `usize` out, ending the borrow before reassigning `model.flow`). `ConfirmEntry` extracts the owned strings into a local before mutating the model. These avoid borrow-checker conflicts; keep them as written.
