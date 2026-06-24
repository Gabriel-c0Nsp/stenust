# Main Menu TUI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the refined figma main menu (titulo coral, menu navegavel adicionar/buscar/sair com descricao inline, rodape) and the reusable UI foundation (camada `ui` na lib, `Theme`, widgets base) sobre a qual as proximas telas serao construidas.

**Architecture:** TEA/FSM. `update` puro reduz `Message` sobre `Model`; `ui::view(&Model)` desenha. A UI vira parte da lib (`src/ui/`), dividida em `theme`, `widgets/`, `screens/`, `view`. Selecao do menu mora no `Model` (TEA puro). Mapeamento tecla -> `Message` vive em `app::input` (testavel). `bin/main.rs` so roda o ciclo de vida do terminal.

**Tech Stack:** Rust 2024, ratatui 0.30, crossterm 0.29, color-eyre. Testes de widget via `ratatui::backend::TestBackend`.

## Global Constraints

- **Cargo** roda a partir de `stenust/` (diretorio do pacote). **Git** roda a partir da raiz do repo `C:\Users\gabri\repos\stenust`.
- **Edition 2024**, ratatui `0.30.0`, crossterm `0.29.0` (ja em `Cargo.toml`).
- **Sem em-dash** em codigo ou comentarios. Codigo autoexplicativo, sem comentarios redundantes.
- **Nomes de binario/teste** evitam as palavras `update`/`setup`/`install`/`patch` (erro OS 740 no Windows). Funcoes/modulos `update` em codigo Rust sao seguros; a restricao e so para nomes de artefato.
- **Sem borda externa** nas telas; fundo preto.
- **Commits convencionais** (cc-hook valida). **Nunca** adicionar `Co-Authored-By: Claude`. **Nunca** dar `git add` em `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/`, `.remember/`.
- **Versao do rodape** vem de `env!("CARGO_PKG_VERSION")`.
- **API ratatui 0.30:** `Layout::vertical([..]).areas(area)` devolve `[Rect; N]`; `Buffer::cell((x,y))` devolve `Option<&Cell>`; `cell.symbol()` e getter; `Cell` expoe `fg`/`bg` como campos publicos; `Style` expoe `fg` (`Option<Color>`) publico. `Paragraph::centered()` e `Line::right_aligned()` existem.
- **Escopo de testes:** este plano deixa verdes `tea_transitions`, `conflict_detection`, `input_mapping`, `ui_widgets`. As suites `conjugation`, `pluralization`, `search`, `steno_representation`, `dictionary_io` permanecem vermelhas de proposito (engine de dominio fora de escopo). Use alvos `--test` especificos para verificar, nao `cargo test` inteiro.

---

## File Structure

| Arquivo | Responsabilidade | Acao |
|---------|------------------|------|
| `stenust/src/lib.rs` | Exporta `app`, `domain`, `ui` | Modificar (`pub mod ui;`) |
| `stenust/src/ui/mod.rs` | Raiz da camada UI | Modificar (registra submodulos) |
| `stenust/src/ui/view.rs` | Despacho de render por `AppFlow` | Modificar (Task 1 import, Task 8 reescrita) |
| `stenust/src/ui/theme.rs` | `Theme`: fonte unica de estilo | Criar |
| `stenust/src/ui/widgets/mod.rs` | Registra widgets | Criar |
| `stenust/src/ui/widgets/title_banner.rs` | Arte STENUST | Criar |
| `stenust/src/ui/widgets/menu.rs` | Menu selecionavel reutilizavel | Criar |
| `stenust/src/ui/widgets/footer.rs` | Rodape | Criar |
| `stenust/src/ui/screens/mod.rs` | Registra telas | Criar |
| `stenust/src/ui/screens/main_menu.rs` | Compoe a tela principal | Criar |
| `stenust/src/app/model.rs` | `Model` + `menu_selection` | Modificar |
| `stenust/src/app/message.rs` | `Message` + variantes de menu | Modificar |
| `stenust/src/app/update.rs` | Reducer puro | Modificar (impl completa) |
| `stenust/src/app/input.rs` | Tecla -> `Message` | Criar |
| `stenust/src/app/mod.rs` | Registra `input` | Modificar |
| `stenust/src/domain/conflict.rs` | `detect_conflict`/`detect_conflicts` | Modificar (impl) |
| `stenust/src/main.rs` | Ciclo de vida + loop | Modificar |
| `stenust/tests/tea_transitions.rs` | Transicoes do menu | Modificar (append) |
| `stenust/tests/input_mapping.rs` | Mapeamento de teclas | Criar |
| `stenust/tests/ui_widgets.rs` | Render dos widgets/tela | Criar |

---

### Task 1: Mover a camada `ui` para a lib (refactor sem mudanca de comportamento)

**Files:**
- Modify: `stenust/src/lib.rs`
- Modify: `stenust/src/ui/view.rs`
- Modify: `stenust/src/main.rs`

**Interfaces:**
- Consumes: nada novo.
- Produces: `stenust::ui::view::view(&Model, &mut Frame)` acessivel pela lib (antes era modulo do bin).

- [ ] **Step 1: Exportar `ui` na lib**

Em `stenust/src/lib.rs`, deixar:

```rust
pub mod app;
pub mod domain;
pub mod ui;
```

- [ ] **Step 2: Corrigir o import do view para caminho de crate**

Em `stenust/src/ui/view.rs`, trocar o import absoluto pelo de crate:

```rust
use ratatui::Frame;
use ratatui::text::Line;
use crate::app::model::{Model, RunningState};

pub fn view(model: &Model, frame: &mut Frame) {
    let status = match model.running_state {
        RunningState::Running => "running",
        RunningState::Done => "done",
    };
    let line = Line::from(format!(
        "stenust [{status}] entries: {}",
        model.dictionary.len()
    ));
    frame.render_widget(line, frame.area());
}
```

- [ ] **Step 3: Apontar o bin para o `ui` da lib**

Em `stenust/src/main.rs`, remover `mod ui;` e usar o caminho da lib. Arquivo completo:

```rust
use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use stenust::ui::view::view;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, Model::default());
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, mut model: Model) -> Result<()> {
    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;
        if let Some(message) = poll_message()? {
            model = update(model, message);
        }
    }
    Ok(())
}

fn poll_message() -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                return Ok(Some(Message::Quit));
            }
        }
    }
    Ok(None)
}
```

- [ ] **Step 4: Verificar compilacao**

Run (de `stenust/`): `cargo build`
Expected: compila sem erros. (Testes de TEA ainda vermelhos: `update` ainda e `todo!()`; isso e resolvido na Task 2.)

- [ ] **Step 5: Commit** (da raiz do repo)

```bash
git add stenust/src/lib.rs stenust/src/ui/view.rs stenust/src/main.rs
git commit -m "refactor: move ui module into the library crate"
```

---

### Task 2: Reducer TEA completo + navegacao do menu + deteccao de conflito

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/message.rs`
- Modify: `stenust/src/app/update.rs`
- Modify: `stenust/src/domain/conflict.rs`
- Test: `stenust/tests/tea_transitions.rs` (append), `stenust/tests/conflict_detection.rs` (ja existe, fica verde)

**Interfaces:**
- Consumes: `Dictionary::{get,line_of,insert}`, `Conflict`, `Entry`, `AddEntryState`, `AppFlow`, `WordCategory`.
- Produces:
  - `Model.menu_selection: usize`
  - `Message::{MenuUp, MenuDown, MenuActivate}`
  - `update(Model, Message) -> Model` (total, sem `todo!`)
  - `detect_conflict(&Dictionary, &str, &str) -> Option<Conflict>`
  - `detect_conflicts(&Dictionary, &[Entry]) -> Vec<Conflict>`

- [ ] **Step 1: Escrever os testes de navegacao (append em `tests/tea_transitions.rs`)**

```rust
#[test]
fn menu_down_advances_selection_with_wraparound() {
    let model = update(Model::default(), Message::MenuDown);
    assert_eq!(model.menu_selection, 1);
    let model = update(model, Message::MenuDown);
    let model = update(model, Message::MenuDown);
    assert_eq!(model.menu_selection, 0);
}

#[test]
fn menu_up_wraps_to_the_last_item() {
    let model = update(Model::default(), Message::MenuUp);
    assert_eq!(model.menu_selection, 2);
}

#[test]
fn activating_adicionar_enters_the_add_flow() {
    let model = update(Model::default(), Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::AddingEntry(_)));
}

#[test]
fn activating_buscar_enters_search() {
    let mut start = Model::default();
    start.menu_selection = 1;
    let model = update(start, Message::MenuActivate);
    assert!(matches!(model.flow, AppFlow::Searching));
}

#[test]
fn activating_sair_stops_the_run_loop() {
    let mut start = Model::default();
    start.menu_selection = 2;
    let model = update(start, Message::MenuActivate);
    assert_eq!(model.running_state, RunningState::Done);
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test tea_transitions`
Expected: erro de compilacao (`menu_selection`, `MenuDown`, etc. nao existem) ou panics `todo!`.

- [ ] **Step 3: Adicionar `menu_selection` ao `Model`**

Em `stenust/src/app/model.rs`, no `struct Model`, acrescentar o campo (mantendo `#[derive(... Default)]`):

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub search_query: String,
    pub conflicts: Vec<Conflict>,
}
```

- [ ] **Step 4: Adicionar as variantes de mensagem**

Em `stenust/src/app/message.rs`, dentro do `enum Message`, acrescentar:

```rust
    MenuUp,
    MenuDown,
    MenuActivate,
```

- [ ] **Step 5: Implementar `detect_conflict` e `detect_conflicts`**

Substituir o conteudo de `stenust/src/domain/conflict.rs` por:

```rust
use crate::domain::dictionary::Dictionary;
use crate::domain::entry::Entry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub steno: String,
    pub existing_translation: String,
    pub new_translation: String,
    pub line: usize,
}

pub fn detect_conflict(
    dictionary: &Dictionary,
    steno: &str,
    translation: &str,
) -> Option<Conflict> {
    match dictionary.get(steno) {
        Some(existing) if existing != translation => Some(Conflict {
            steno: steno.to_string(),
            existing_translation: existing.to_string(),
            new_translation: translation.to_string(),
            line: dictionary.line_of(steno).unwrap_or(0),
        }),
        _ => None,
    }
}

pub fn detect_conflicts(dictionary: &Dictionary, candidates: &[Entry]) -> Vec<Conflict> {
    candidates
        .iter()
        .filter_map(|entry| detect_conflict(dictionary, &entry.steno, &entry.translation))
        .collect()
}
```

- [ ] **Step 6: Implementar o reducer**

Substituir o conteudo de `stenust/src/app/update.rs` por:

```rust
use crate::app::message::Message;
use crate::app::model::{AddEntryState, AppFlow, Model, RunningState};
use crate::domain::conflict::detect_conflict;

const MENU_LEN: usize = 3;

pub fn update(mut model: Model, message: Message) -> Model {
    match message {
        Message::Quit => model.running_state = RunningState::Done,
        Message::MenuUp => {
            if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + MENU_LEN - 1) % MENU_LEN;
            }
        }
        Message::MenuDown => {
            if model.flow == AppFlow::Browsing {
                model.menu_selection = (model.menu_selection + 1) % MENU_LEN;
            }
        }
        Message::MenuActivate => {
            if model.flow == AppFlow::Browsing {
                match model.menu_selection {
                    0 => model.flow = AppFlow::AddingEntry(AddEntryState::default()),
                    1 => model.flow = AppFlow::Searching,
                    _ => model.running_state = RunningState::Done,
                }
            }
        }
        Message::StartAddEntry => model.flow = AppFlow::AddingEntry(AddEntryState::default()),
        Message::StartSearch => model.flow = AppFlow::Searching,
        Message::InputSteno(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.steno = value;
            }
        }
        Message::InputTranslation(value) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.translation = value;
            }
        }
        Message::SelectCategory(category) => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.category = Some(category);
            }
        }
        Message::AdvanceFlexao | Message::SkipFlexao => {
            if let AppFlow::AddingEntry(state) = &mut model.flow {
                state.flexao_index += 1;
            }
        }
        Message::ConfirmEntry => {
            if let AppFlow::AddingEntry(state) = model.flow.clone() {
                if let Some(conflict) =
                    detect_conflict(&model.dictionary, &state.steno, &state.translation)
                {
                    model.conflicts.push(conflict);
                }
                model.dictionary.insert(state.steno, state.translation);
            }
        }
        Message::UpdateSearchQuery(query) => model.search_query = query,
        Message::Cancel => model.flow = AppFlow::Browsing,
    }
    model
}
```

- [ ] **Step 7: Rodar os testes alvo**

Run (de `stenust/`): `cargo test --test tea_transitions --test conflict_detection`
Expected: PASS em todos (9 transicoes preexistentes + 5 novas + 5 de conflito).

- [ ] **Step 8: Commit** (da raiz do repo)

```bash
git add stenust/src/app/model.rs stenust/src/app/message.rs stenust/src/app/update.rs stenust/src/domain/conflict.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): implement update reducer with menu navigation and conflict detection"
```

---

### Task 3: Mapeamento de teclas (`app::input`)

**Files:**
- Create: `stenust/src/app/input.rs`
- Modify: `stenust/src/app/mod.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `Model`, `AppFlow`, `Message`, `crossterm::event::{KeyCode, KeyEvent}`.
- Produces: `stenust::app::input::map_key(&Model, KeyEvent) -> Option<Message>`.

- [ ] **Step 1: Escrever os testes (`tests/input_mapping.rs`)**

```rust
use crossterm::event::{KeyCode, KeyEvent};
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::Model;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

#[test]
fn browsing_arrows_and_vim_keys_map_to_menu_navigation() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(map_key(&model, key(KeyCode::Char('j'))), Some(Message::MenuDown));
    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::MenuUp));
    assert_eq!(map_key(&model, key(KeyCode::Char('k'))), Some(Message::MenuUp));
}

#[test]
fn enter_activates_and_q_or_esc_quit() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Enter)), Some(Message::MenuActivate));
    assert_eq!(map_key(&model, key(KeyCode::Char('q'))), Some(Message::Quit));
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Quit));
}

#[test]
fn unmapped_key_yields_nothing() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Char('z'))), None);
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test input_mapping`
Expected: erro de compilacao (`stenust::app::input` nao existe).

- [ ] **Step 3: Registrar o modulo**

Em `stenust/src/app/mod.rs`, acrescentar:

```rust
pub mod input;
pub mod message;
pub mod model;
pub mod update;
```

- [ ] **Step 4: Implementar `map_key` (`stenust/src/app/input.rs`)**

```rust
use crossterm::event::{KeyCode, KeyEvent};

use crate::app::message::Message;
use crate::app::model::{AppFlow, Model};

pub fn map_key(model: &Model, key: KeyEvent) -> Option<Message> {
    if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
        return Some(Message::Quit);
    }

    match model.flow {
        AppFlow::Browsing => match key.code {
            KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
            KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
            KeyCode::Enter => Some(Message::MenuActivate),
            _ => None,
        },
        _ => None,
    }
}
```

- [ ] **Step 5: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test input_mapping`
Expected: PASS.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/app/mod.rs stenust/src/app/input.rs stenust/tests/input_mapping.rs
git commit -m "feat(app): map key events to messages"
```

---

### Task 4: Theme (fonte unica de estilo)

**Files:**
- Create: `stenust/src/ui/theme.rs`
- Modify: `stenust/src/ui/mod.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Produces: `stenust::ui::theme::Theme` (`Copy`) com campos `pub` `title, selected, description, normal, footer, link: Style`, e `Theme::default()`.

- [ ] **Step 1: Criar o arquivo de teste com o teste de tema (`tests/ui_widgets.rs`)**

```rust
use stenust::ui::theme::Theme;

#[test]
fn default_theme_uses_distinct_styles_per_state() {
    let theme = Theme::default();
    assert_ne!(theme.selected, theme.normal);
    assert_ne!(theme.title, theme.normal);
    assert_ne!(theme.description, theme.selected);
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: erro de compilacao (`stenust::ui::theme` nao existe).

- [ ] **Step 3: Registrar o modulo**

Em `stenust/src/ui/mod.rs`:

```rust
pub mod theme;
pub mod view;
```

- [ ] **Step 4: Implementar `Theme` (`stenust/src/ui/theme.rs`)**

```rust
use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub title: Style,
    pub selected: Style,
    pub description: Style,
    pub normal: Style,
    pub footer: Style,
    pub link: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            title: Style::new().fg(Color::Rgb(255, 122, 92)),
            selected: Style::new().fg(Color::Rgb(74, 222, 128)),
            description: Style::new().fg(Color::Rgb(156, 163, 175)),
            normal: Style::new().fg(Color::Rgb(229, 231, 235)),
            footer: Style::new().fg(Color::Rgb(209, 213, 219)),
            link: Style::new()
                .fg(Color::Rgb(96, 165, 250))
                .add_modifier(Modifier::UNDERLINED),
        }
    }
}
```

- [ ] **Step 5: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/ui/mod.rs stenust/src/ui/theme.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add theme palette"
```

---

### Task 5: Widget TitleBanner (arte STENUST)

**Files:**
- Create: `stenust/src/ui/widgets/mod.rs`
- Create: `stenust/src/ui/widgets/title_banner.rs`
- Modify: `stenust/src/ui/mod.rs`
- Test: `stenust/tests/ui_widgets.rs` (append)

**Interfaces:**
- Consumes: `Theme`.
- Produces: `stenust::ui::widgets::title_banner::TitleBanner<'a>` (impl `Widget`), com `TitleBanner::new(&Theme)` e const `TitleBanner::HEIGHT: u16`.

- [ ] **Step 1: Escrever o teste (append em `tests/ui_widgets.rs`)**

```rust
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::widgets::Widget;
use stenust::ui::widgets::title_banner::TitleBanner;

#[test]
fn title_banner_renders_art_in_the_title_color() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 10);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(TitleBanner::new(&theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row0: String = (0..80)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().to_string())
        .collect();
    assert!(row0.contains("███████╗"), "row0 = {row0:?}");

    let first_x = (0..80)
        .find(|&x| buf.cell((x, 0)).unwrap().symbol() != " ")
        .expect("expected painted glyphs on row 0");
    assert_eq!(buf.cell((first_x, 0)).unwrap().fg, theme.title.fg.unwrap());
}
```

Note: `use ratatui::widgets::Widget;` so o teste tem o trait em escopo se chamar `.render`; aqui usamos `f.render_widget`, mas manter o import nao atrapalha. Se o linter reclamar de import nao usado, remova-o.

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: erro de compilacao (`stenust::ui::widgets` nao existe).

- [ ] **Step 3: Registrar os modulos**

Em `stenust/src/ui/mod.rs`:

```rust
pub mod theme;
pub mod view;
pub mod widgets;
```

Criar `stenust/src/ui/widgets/mod.rs`:

```rust
pub mod title_banner;
```

- [ ] **Step 4: Implementar `TitleBanner` (`stenust/src/ui/widgets/title_banner.rs`)**

```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

const ART: &str = include_str!("../../../stenust.txt");

pub struct TitleBanner<'a> {
    theme: &'a Theme,
}

impl<'a> TitleBanner<'a> {
    pub const HEIGHT: u16 = 7;

    pub fn new(theme: &'a Theme) -> Self {
        Self { theme }
    }
}

impl Widget for TitleBanner<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(Text::raw(ART))
            .style(self.theme.title)
            .centered()
            .render(area, buf);
    }
}
```

Note: `include_str!` e relativo ao arquivo-fonte; de `src/ui/widgets/title_banner.rs` ate a raiz do crate (`stenust/stenust.txt`) sao tres niveis: `../../../stenust.txt`.

- [ ] **Step 5: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/ui/mod.rs stenust/src/ui/widgets/mod.rs stenust/src/ui/widgets/title_banner.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add title banner widget"
```

---

### Task 6: Widget Menu (selecionavel, com descricao inline)

**Files:**
- Create: `stenust/src/ui/widgets/menu.rs`
- Modify: `stenust/src/ui/widgets/mod.rs`
- Test: `stenust/tests/ui_widgets.rs` (append)

**Interfaces:**
- Consumes: `Theme`.
- Produces:
  - `stenust::ui::widgets::menu::MenuItem` com `MenuItem::new(impl Into<String>, Option<String>)` e campos `pub label: String`, `pub description: Option<String>`.
  - `stenust::ui::widgets::menu::Menu<'a>` (impl `Widget`) com `Menu::new(&[MenuItem], usize, &Theme)`.

- [ ] **Step 1: Escrever o teste (append em `tests/ui_widgets.rs`)**

```rust
use stenust::ui::widgets::menu::{Menu, MenuItem};

#[test]
fn menu_marks_the_selected_item_with_arrow_and_inline_description() {
    let theme = Theme::default();
    let items = vec![
        MenuItem::new("adicionar", Some("adicione novas palavras ao dicionario".into())),
        MenuItem::new("buscar", None),
        MenuItem::new("sair", None),
    ];

    let backend = TestBackend::new(60, 3);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Menu::new(&items, 0, &theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row = |y: u16| -> String {
        (0..60).map(|x| buf.cell((x, y)).unwrap().symbol().to_string()).collect()
    };

    assert!(row(0).starts_with("> adicionar"));
    assert!(row(0).contains("adicione novas palavras ao dicionario"));
    assert!(row(1).starts_with("  buscar"));
    assert!(!row(1).contains("adicione"));
    assert!(row(2).starts_with("  sair"));

    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.selected.fg.unwrap());
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: erro de compilacao (`menu` nao existe).

- [ ] **Step 3: Registrar o modulo**

Em `stenust/src/ui/widgets/mod.rs`:

```rust
pub mod menu;
pub mod title_banner;
```

- [ ] **Step 4: Implementar `Menu` (`stenust/src/ui/widgets/menu.rs`)**

```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct MenuItem {
    pub label: String,
    pub description: Option<String>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, description: Option<String>) -> Self {
        Self {
            label: label.into(),
            description,
        }
    }
}

pub struct Menu<'a> {
    items: &'a [MenuItem],
    selected: usize,
    theme: &'a Theme,
}

impl<'a> Menu<'a> {
    pub fn new(items: &'a [MenuItem], selected: usize, theme: &'a Theme) -> Self {
        Self {
            items,
            selected,
            theme,
        }
    }
}

impl Widget for Menu<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let lines: Vec<Line> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let active = index == self.selected;
                let (prefix, label_style) = if active {
                    ("> ", self.theme.selected)
                } else {
                    ("  ", self.theme.normal)
                };
                let mut spans = vec![
                    Span::styled(prefix, self.theme.selected),
                    Span::styled(item.label.clone(), label_style),
                ];
                if active {
                    if let Some(description) = &item.description {
                        spans.push(Span::raw("    "));
                        spans.push(Span::styled(description.clone(), self.theme.description));
                    }
                }
                Line::from(spans)
            })
            .collect();

        Paragraph::new(lines).render(area, buf);
    }
}
```

- [ ] **Step 5: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/ui/widgets/mod.rs stenust/src/ui/widgets/menu.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add selectable menu widget"
```

---

### Task 7: Widget Footer

**Files:**
- Create: `stenust/src/ui/widgets/footer.rs`
- Modify: `stenust/src/ui/widgets/mod.rs`
- Test: `stenust/tests/ui_widgets.rs` (append)

**Interfaces:**
- Consumes: `Theme`.
- Produces: `stenust::ui::widgets::footer::Footer<'a>` (impl `Widget`) com `Footer::new(&Theme)`.

- [ ] **Step 1: Escrever o teste (append em `tests/ui_widgets.rs`)**

```rust
use stenust::ui::widgets::footer::Footer;

#[test]
fn footer_shows_star_message_user_and_version() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row: String = (0..80)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().to_string())
        .collect();

    assert!(row.contains("considere deixar uma estrela :)"));
    assert!(row.contains("Gabriel-c0Nsp"));
    assert!(row.contains(&format!("v{}", env!("CARGO_PKG_VERSION"))));
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: erro de compilacao (`footer` nao existe).

- [ ] **Step 3: Registrar o modulo**

Em `stenust/src/ui/widgets/mod.rs`:

```rust
pub mod footer;
pub mod menu;
pub mod title_banner;
```

- [ ] **Step 4: Implementar `Footer` (`stenust/src/ui/widgets/footer.rs`)**

```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct Footer<'a> {
    theme: &'a Theme,
}

impl<'a> Footer<'a> {
    pub fn new(theme: &'a Theme) -> Self {
        Self { theme }
    }
}

impl Widget for Footer<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let version = env!("CARGO_PKG_VERSION");
        let line = Line::from(vec![
            Span::styled("considere deixar uma estrela :)   ", self.theme.footer),
            Span::styled("Gabriel-c0Nsp", self.theme.link),
            Span::styled(format!("   v{version}"), self.theme.footer),
        ])
        .right_aligned();

        Paragraph::new(line).render(area, buf);
    }
}
```

- [ ] **Step 5: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/ui/widgets/mod.rs stenust/src/ui/widgets/footer.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): add footer widget"
```

---

### Task 8: Tela main_menu + despacho do view

**Files:**
- Create: `stenust/src/ui/screens/mod.rs`
- Create: `stenust/src/ui/screens/main_menu.rs`
- Modify: `stenust/src/ui/mod.rs`
- Modify: `stenust/src/ui/view.rs`
- Test: `stenust/tests/ui_widgets.rs` (append)

**Interfaces:**
- Consumes: `Model`, `AppFlow`, `Theme`, `TitleBanner`, `Menu`, `MenuItem`, `Footer`.
- Produces:
  - `stenust::ui::screens::main_menu::render(&Model, &Theme, &mut Frame)`
  - `stenust::ui::view::view(&Model, &mut Frame)` (despacha por `AppFlow`).

- [ ] **Step 1: Escrever o teste de fumaca da tela (append em `tests/ui_widgets.rs`)**

```rust
use stenust::app::model::Model;

#[test]
fn main_menu_screen_shows_title_menu_and_footer() {
    let model = Model::default();
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::main_menu::render(&model, &theme, f))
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

    assert!(dump.contains("███████╗"), "missing title art");
    assert!(dump.contains("> adicionar"), "missing selected menu item");
    assert!(dump.contains("adicione novas palavras ao dicionario"), "missing description");
    assert!(dump.contains("Gabriel-c0Nsp"), "missing footer");
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: erro de compilacao (`screens` nao existe).

- [ ] **Step 3: Registrar os modulos**

Em `stenust/src/ui/mod.rs`:

```rust
pub mod screens;
pub mod theme;
pub mod view;
pub mod widgets;
```

Criar `stenust/src/ui/screens/mod.rs`:

```rust
pub mod main_menu;
```

- [ ] **Step 4: Implementar a tela (`stenust/src/ui/screens/main_menu.rs`)**

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use crate::app::model::Model;
use crate::ui::theme::Theme;
use crate::ui::widgets::footer::Footer;
use crate::ui::widgets::menu::{Menu, MenuItem};
use crate::ui::widgets::title_banner::TitleBanner;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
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
    frame.render_widget(Menu::new(&items, model.menu_selection, theme), menu_inner);

    frame.render_widget(Footer::new(theme), footer_area);
}

fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            "adicionar",
            Some("adicione novas palavras ao dicionario".into()),
        ),
        MenuItem::new("buscar", None),
        MenuItem::new("sair", None),
    ]
}
```

- [ ] **Step 5: Reescrever o despacho (`stenust/src/ui/view.rs`)**

```rust
use ratatui::Frame;
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::ui::screens::main_menu;
use crate::ui::theme::Theme;

pub fn view(model: &Model, frame: &mut Frame) {
    let theme = Theme::default();
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        _ => placeholder(frame),
    }
}

fn placeholder(frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Paragraph::new("em construcao - <q> para sair"), area);
}
```

- [ ] **Step 6: Rodar para ver passar**

Run (de `stenust/`): `cargo test --test ui_widgets`
Expected: PASS (todos os testes de widget + tela).

- [ ] **Step 7: Commit** (da raiz do repo)

```bash
git add stenust/src/ui/mod.rs stenust/src/ui/screens/mod.rs stenust/src/ui/screens/main_menu.rs stenust/src/ui/view.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): render main menu screen"
```

---

### Task 9: Ligar o menu ao loop de eventos + verificacao final

**Files:**
- Modify: `stenust/src/main.rs`

**Interfaces:**
- Consumes: `stenust::app::input::map_key`, `stenust::ui::view::view`, `update`, `Model`.
- Produces: binario que mostra o menu principal navegavel.

- [ ] **Step 1: Reescrever o loop do bin (`stenust/src/main.rs`)**

```rust
use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use stenust::ui::view::view;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, Model::default());
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, mut model: Model) -> Result<()> {
    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;
        if let Some(message) = poll_message(&model)? {
            model = update(model, message);
        }
    }
    Ok(())
}

fn poll_message(model: &Model) -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            return Ok(map_key(model, key));
        }
    }
    Ok(None)
}
```

- [ ] **Step 2: Compilar**

Run (de `stenust/`): `cargo build`
Expected: compila sem erros nem warnings.

- [ ] **Step 3: Rodar os testes em escopo**

Run (de `stenust/`): `cargo test --test tea_transitions --test conflict_detection --test input_mapping --test ui_widgets`
Expected: PASS em todos.

- [ ] **Step 4: Lint e formatacao**

Run (de `stenust/`): `cargo clippy --all-targets` e `cargo fmt`
Expected: clippy sem warnings; fmt nao altera nada (ou aplique e re-commit se alterar).

- [ ] **Step 5: Verificacao manual**

Run (de `stenust/`): `cargo run`
Expected: titulo STENUST coral centralizado; `adicionar` em verde com a descricao a direita; `↑/↓` (ou `k/j`) movem a selecao com wraparound; `Enter` em `sair` (ou `q`/`Esc`) encerra. Conferir contra o figma refinado.

- [ ] **Step 6: Commit** (da raiz do repo)

```bash
git add stenust/src/main.rs
git commit -m "feat: wire main menu into the event loop"
```

---

## Integracao (apos todas as tasks)

Com os testes em escopo verdes e a verificacao manual ok, integrar na branch do epico:

```bash
git checkout feat/tui-views
git merge --no-ff feat/tui-main-menu
```

Telas futuras (`add_menu`, `add`, `add_variation`, conflito, busca) saem de `feat/tui-views` em branches proprias, reutilizando `Theme`, `Menu`, `TitleBanner`, `Footer`.

---

## Self-Review

**Spec coverage:**
- Camada `ui` na lib -> Task 1. `Theme` fonte unica -> Task 4. Widgets `TitleBanner`/`Menu`/`Footer` -> Tasks 5/6/7. Tela `main_menu` sem borda -> Task 8. `menu_selection` + mensagens + reducer -> Task 2. `app::input` -> Task 3. `main.rs` fino -> Task 9. Testes (TEA menu, input, widgets via TestBackend) -> Tasks 2/3/4-8. Criterios de aceite (clippy/fmt/run) -> Task 9. Branch/merge -> secao Integracao.
- Descricao inline apenas no item ativo -> testada na Task 6. Versao dinamica do rodape -> Task 7. Layout sem borda -> Tasks 5-8 (nenhum `Block` de borda).

**Placeholder scan:** nenhum TBD/TODO; todo passo de codigo traz o codigo completo; comandos com saida esperada.

**Type consistency:** `Menu::new(&[MenuItem], usize, &Theme)`, `MenuItem::new(impl Into<String>, Option<String>)`, `TitleBanner::new(&Theme)` + `HEIGHT`, `Footer::new(&Theme)`, `map_key(&Model, KeyEvent) -> Option<Message>`, `main_menu::render(&Model, &Theme, &mut Frame)`, `detect_conflict(&Dictionary, &str, &str) -> Option<Conflict>` consistentes entre definicao e uso. `Model.menu_selection: usize` e `Message::{MenuUp,MenuDown,MenuActivate}` usados de forma uniforme em update/input/testes.
