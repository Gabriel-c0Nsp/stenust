# Busca no dicionario - Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implementar a tela de busca do dicionario (RF-03.1 e RF-03.2), transformando `AppFlow::Searching` de beco sem saida em um navegador com filtro em tempo real.

**Architecture:** TEA/FSM. O modulo `domain/search.rs` expoe uma primitiva de casamento pura; `update` cacheia os indices filtrados dentro de `AppFlow::Searching(SearchState)` e limita a rolagem; a `view` permanece imutavel e apenas fatia o resultado ja calculado.

**Tech Stack:** Rust 2024, Ratatui 0.30, crossterm 0.29, serde_json (feature `preserve_order`). Nenhuma dependencia nova.

**Spec:** `docs/superpowers/specs/2026-07-20-busca-dicionario-design.md`

## Global Constraints

- Todos os comandos rodam de `stenust/` (diretorio do pacote Cargo).
- Sem em dashes em codigo ou comentario. Use hifen, virgula, ou reescreva.
- Evite comentarios. Nomes claros e funcoes com uma responsabilidade so.
- Commits seguem Conventional Commits; o hook `cc-hook` rejeita fora do formato.
- Nunca adicione `Co-Authored-By: Claude` nem equivalente. Nunca faca `git add` de `CLAUDE.md`, `.claude/`, `.idea/` ou `.zed/`.
- `cargo test` precisa terminar verde ao fim de cada task. `cargo clippy` sem warnings e `cargo fmt` aplicado antes de cada commit.
- Diacriticos do portugues cobertos pela dobra: `á à â ã` -> `a`, `é ê è` -> `e`, `í ì î` -> `i`, `ó ô õ ò` -> `o`, `ú ù û ü` -> `u`, `ç` -> `c`.
- `PAGE_STEP` vale `10`.
- Numero de linha exibido e `indice + 2`, a mesma regra de `Dictionary::line_of`.

---

### Task 1: Primitiva de casamento e funcoes de busca

**Files:**
- Modify: `stenust/src/domain/search.rs` (arquivo inteiro, hoje so tem dois `todo!()`)
- Test: `stenust/tests/search.rs`

**Interfaces:**
- Consumes: `Dictionary::entries() -> &[Entry]`, `Entry { pub steno: String, pub translation: String }`
- Produces:
  - `pub fn matches(haystack: &str, query: &str) -> bool`
  - `pub fn search_by_steno<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry>`
  - `pub fn search_by_translation<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry>`
  - `pub fn search(dictionary: &Dictionary, query: &str) -> Vec<usize>`

- [ ] **Step 1: Substituir a suite de testes inteira**

Reescreva `stenust/tests/search.rs` com este conteudo. Os quatro testes existentes perdem o `#[ignore]`, e `translation_search_is_case_insensitive` troca a query de `"GATO"` para `"CORRER"`, porque `"gatos".contains("gato")` e verdadeiro e faria o teste esperar 1 resultado onde a semantica de substring produz 2.

```rust
use stenust::domain::dictionary::Dictionary;
use stenust::domain::search::{matches, search, search_by_steno, search_by_translation};

fn sample_dictionary() -> Dictionary {
    Dictionary::from_pairs([
        ("KAT", "gato"),
        ("KATS", "gatos"),
        ("KAU", "cao"),
        ("KOR", "correr"),
    ])
}

#[test]
fn finds_entries_whose_steno_contains_the_query() {
    let dictionary = sample_dictionary();

    let results = search_by_steno(&dictionary, "KAT");

    let stenos: Vec<&str> = results.iter().map(|entry| entry.steno.as_str()).collect();
    assert_eq!(stenos, vec!["KAT", "KATS"]);
}

#[test]
fn finds_entries_whose_translation_contains_the_query() {
    let dictionary = sample_dictionary();

    let results = search_by_translation(&dictionary, "gat");

    let translations: Vec<&str> = results
        .iter()
        .map(|entry| entry.translation.as_str())
        .collect();
    assert_eq!(translations, vec!["gato", "gatos"]);
}

#[test]
fn translation_search_is_case_insensitive() {
    let dictionary = sample_dictionary();

    let results = search_by_translation(&dictionary, "CORRER");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].translation, "correr");
}

#[test]
fn steno_search_is_case_insensitive() {
    let dictionary = sample_dictionary();

    let results = search_by_steno(&dictionary, "kor");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].steno, "KOR");
}

#[test]
fn returns_no_results_when_nothing_matches() {
    let dictionary = sample_dictionary();

    assert!(search_by_steno(&dictionary, "ZZZ").is_empty());
    assert!(search_by_translation(&dictionary, "xyz").is_empty());
}

#[test]
fn unified_search_matches_either_field() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("SKWR", "kata"), ("PWEU", "bebo")]);

    assert_eq!(search(&dictionary, "kat"), vec![0, 1]);
}

#[test]
fn empty_query_returns_every_entry() {
    let dictionary = sample_dictionary();

    assert_eq!(search(&dictionary, ""), vec![0, 1, 2, 3]);
}

#[test]
fn plain_query_matches_accented_and_unaccented_forms() {
    let dictionary = Dictionary::from_pairs([
        ("SKTA*EUBP", "distancia"),
        ("SKTAEUBPS", "distância"),
        ("KAT", "gato"),
    ]);

    assert_eq!(search(&dictionary, "distancia"), vec![0, 1]);
}

#[test]
fn accented_query_matches_only_the_accented_form() {
    let dictionary = Dictionary::from_pairs([
        ("SKTA*EUBP", "distancia"),
        ("SKTAEUBPS", "distância"),
    ]);

    assert_eq!(search(&dictionary, "distância"), vec![1]);
}

#[test]
fn cedilla_folds_to_c_for_a_plain_query() {
    let dictionary = Dictionary::from_pairs([("SKAUS", "execução"), ("KAT", "gato")]);

    assert_eq!(search(&dictionary, "execucao"), vec![0]);
}

#[test]
fn plover_operators_are_searchable_content() {
    let dictionary = Dictionary::from_pairs([("EUWPHS", "{^i^}"), ("KAT", "gato")]);

    assert_eq!(search(&dictionary, "{^"), vec![0]);
}

#[test]
fn json_separators_do_not_match_every_entry() {
    let dictionary = Dictionary::from_pairs([
        ("KAT", "gato"),
        ("PHRO*R", "{PLOVER:TOGGLE}"),
        ("KAU", "cao"),
    ]);

    assert_eq!(search(&dictionary, ":"), vec![1]);
}

#[test]
fn quotes_only_match_when_they_are_part_of_the_value() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KWOT", "\"citacao\"")]);

    assert_eq!(search(&dictionary, "\""), vec![1]);
}

#[test]
fn matches_is_case_and_accent_aware() {
    assert!(matches("distância", "DISTANCIA"));
    assert!(!matches("distancia", "distância"));
    assert!(matches("{PLOVER:TOGGLE}", ":"));
}
```

- [ ] **Step 2: Rodar a suite para ver falhar**

Run: `cargo test --test search`
Expected: FAIL na compilacao, com `cannot find function 'matches' in module 'stenust::domain::search'` e `cannot find function 'search'`.

- [ ] **Step 3: Implementar o modulo**

Substitua `stenust/src/domain/search.rs` inteiro:

```rust
use crate::domain::dictionary::Dictionary;
use crate::domain::entry::Entry;

fn fold_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' | 'è' => 'e',
        'í' | 'ì' | 'î' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        other => other,
    }
}

fn has_diacritics(text: &str) -> bool {
    text.to_lowercase().chars().any(|c| fold_char(c) != c)
}

fn normalize(text: &str, fold: bool) -> String {
    let lowered = text.to_lowercase();
    if fold {
        lowered.chars().map(fold_char).collect()
    } else {
        lowered
    }
}

pub fn matches(haystack: &str, query: &str) -> bool {
    let fold = !has_diacritics(query);
    normalize(haystack, fold).contains(&normalize(query, fold))
}

pub fn search_by_steno<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry> {
    dictionary
        .entries()
        .iter()
        .filter(|entry| matches(&entry.steno, query))
        .collect()
}

pub fn search_by_translation<'a>(dictionary: &'a Dictionary, query: &str) -> Vec<&'a Entry> {
    dictionary
        .entries()
        .iter()
        .filter(|entry| matches(&entry.translation, query))
        .collect()
}

pub fn search(dictionary: &Dictionary, query: &str) -> Vec<usize> {
    dictionary
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, entry)| matches(&entry.steno, query) || matches(&entry.translation, query))
        .map(|(index, _)| index)
        .collect()
}
```

- [ ] **Step 4: Rodar a suite para ver passar**

Run: `cargo test --test search`
Expected: PASS, 14 passed, 0 ignored.

- [ ] **Step 5: Confirmar que nada mais quebrou**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde. A contagem total de testes sobe, e a de `ignored` cai em 4.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/domain/search.rs stenust/tests/search.rs
git commit -m "feat(search): match dictionary entries by steno and translation"
```

---

### Task 2: SearchState e transicoes do TEA

**Files:**
- Modify: `stenust/src/app/model.rs`
- Modify: `stenust/src/app/message.rs`
- Modify: `stenust/src/app/update.rs`
- Test: `stenust/tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `search(&Dictionary, &str) -> Vec<usize>` da Task 1; `TextInput::apply(&mut self, op: EditOp)` e `TextInput::value(&self) -> &str` de `app/text_input.rs`
- Produces:
  - `pub struct SearchState { pub query: TextInput, pub results: Vec<usize>, pub scroll: usize }` em `app::model`
  - `AppFlow::Searching(SearchState)` (deixa de ser variante unitaria)
  - `Message::ScrollUp`, `Message::ScrollDown`, `Message::ScrollPageUp`, `Message::ScrollPageDown`
  - `pub const PAGE_STEP: usize = 10;` em `app::update`
- Removidos: `Model.search_query` e `Message::UpdateSearchQuery(String)`, ambos sem produtor nem consumidor hoje.

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/tea_transitions.rs`:

```rust
fn searching_state(model: &Model) -> &stenust::app::model::SearchState {
    match &model.flow {
        AppFlow::Searching(state) => state,
        other => panic!("expected Searching, got {other:?}"),
    }
}

fn model_with_dictionary() -> Model {
    Model {
        dictionary: Dictionary::from_pairs([
            ("KAT", "gato"),
            ("KATS", "gatos"),
            ("KAU", "cao"),
            ("KOR", "correr"),
        ]),
        ..Model::default()
    }
}

#[test]
fn entering_search_lists_the_whole_dictionary() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    assert_eq!(searching_state(&model).results, vec![0, 1, 2, 3]);
}

#[test]
fn activating_the_search_menu_item_also_lists_everything() {
    let mut model = model_with_dictionary();
    model.menu_selection = 1;

    let model = apply(model, Message::MenuActivate);

    assert_eq!(searching_state(&model).results, vec![0, 1, 2, 3]);
}

#[test]
fn typing_filters_the_results() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('g')));
    let model = apply(model, Message::EditInput(EditOp::Insert('a')));
    let model = apply(model, Message::EditInput(EditOp::Insert('t')));

    let state = searching_state(&model);
    assert_eq!(state.query.value(), "gat");
    assert_eq!(state.results, vec![0, 1]);
}

#[test]
fn typing_resets_the_scroll() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::EditInput(EditOp::Insert('g')));

    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn scrolling_stops_at_both_ends() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    let model = apply(model, Message::ScrollUp);
    assert_eq!(searching_state(&model).scroll, 0);

    let model = apply(model, Message::ScrollPageDown);
    assert_eq!(searching_state(&model).scroll, 3);

    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 3);
}

#[test]
fn scrolling_an_empty_result_set_stays_at_zero() {
    let model = apply(model_with_dictionary(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('z')));
    assert!(searching_state(&model).results.is_empty());

    let model = apply(model, Message::ScrollDown);

    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn cancel_leaves_search_without_quitting_the_app() {
    let model = apply(model_with_dictionary(), Message::StartSearch);

    let model = apply(model, Message::Cancel);

    assert_eq!(model.flow, AppFlow::Browsing);
    assert_eq!(model.running_state, RunningState::Running);
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test tea_transitions`
Expected: FAIL na compilacao, com `no variant or associated item named 'ScrollDown'` e `expected tuple struct or tuple variant, found unit variant 'Searching'`.

- [ ] **Step 3: Adicionar `SearchState` e mudar `AppFlow`**

Em `stenust/src/app/model.rs`, acrescente a struct depois de `AddEntryState`:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchState {
    pub query: TextInput,
    pub results: Vec<usize>,
    pub scroll: usize,
}
```

Troque a variante em `AppFlow`:

```rust
    Searching(SearchState),
```

E remova o campo `search_query` de `Model`, que fica assim:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub conflicts: Vec<Conflict>,
}
```

- [ ] **Step 4: Ajustar as mensagens**

Em `stenust/src/app/message.rs`, remova `UpdateSearchQuery(String)` e acrescente as quatro de rolagem, deixando o enum assim:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Quit,
    MenuUp,
    MenuDown,
    MenuActivate,
    StartAddEntry,
    InputSteno(String),
    InputTranslation(String),
    SelectCategory(WordCategory),
    EditInput(EditOp),
    ToggleField,
    AdvanceFlexao,
    SkipFlexao,
    ConfirmEntry,
    StartSearch,
    ScrollUp,
    ScrollDown,
    ScrollPageUp,
    ScrollPageDown,
    Cancel,
}
```

- [ ] **Step 5: Ligar as transicoes no `update`**

Em `stenust/src/app/update.rs`:

Nos imports, troque a linha de `model` e acrescente a de `search`:

```rust
use crate::app::model::{AddEntryState, AddField, AppFlow, Model, RunningState, SearchState};
use crate::domain::search::search;
```

Acrescente a constante junto das outras:

```rust
pub const PAGE_STEP: usize = 10;
```

No braco `Message::MenuActivate`, dentro do `match model.menu_selection`, troque o caso `1`:

```rust
                    1 => {
                        model.flow = AppFlow::Searching(SearchState::default());
                        recompute_search(&mut model);
                    }
```

Troque o braco `Message::StartSearch` inteiro:

```rust
        Message::StartSearch => {
            model.flow = AppFlow::Searching(SearchState::default());
            recompute_search(&mut model);
        }
```

Troque o braco `Message::EditInput` inteiro, para que ele passe a rotear tambem o estado de busca:

```rust
        Message::EditInput(op) => {
            match &mut model.flow {
                AppFlow::AddingEntry(state) => match state.focused {
                    AddField::Steno => state.steno.apply(op),
                    AddField::Translation => state.translation.apply(op),
                },
                AppFlow::Searching(state) => state.query.apply(op),
                _ => {}
            }
            recompute_conflicts(&mut model);
            recompute_search(&mut model);
        }
```

Remova o braco `Message::UpdateSearchQuery(query) => model.search_query = query,` e ponha os quatro de rolagem no lugar:

```rust
        Message::ScrollUp => scroll_by(&mut model, -1),
        Message::ScrollDown => scroll_by(&mut model, 1),
        Message::ScrollPageUp => scroll_by(&mut model, -(PAGE_STEP as isize)),
        Message::ScrollPageDown => scroll_by(&mut model, PAGE_STEP as isize),
```

E acrescente as duas funcoes auxiliares no fim do arquivo, ao lado de `recompute_conflicts`:

```rust
fn recompute_search(model: &mut Model) {
    let results = match &model.flow {
        AppFlow::Searching(state) => search(&model.dictionary, state.query.value()),
        _ => return,
    };
    if let AppFlow::Searching(state) = &mut model.flow {
        state.results = results;
        state.scroll = 0;
    }
}

fn scroll_by(model: &mut Model, delta: isize) {
    if let AppFlow::Searching(state) = &mut model.flow {
        let last = state.results.len().saturating_sub(1) as isize;
        state.scroll = (state.scroll as isize + delta).clamp(0, last) as usize;
    }
}
```

O braco `Message::Cancel` nao muda: `AppFlow::Searching(_)` ja cai no ramo `_ => AppFlow::Browsing`.

- [ ] **Step 6: Rodar para ver passar**

Run: `cargo test --test tea_transitions`
Expected: PASS. Os 7 testes novos passam junto com os que ja existiam.

- [ ] **Step 7: Confirmar a suite inteira e o lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde. Se `clippy` reclamar de `AppFlow` grande demais por causa do `SearchState`, nao suprima o lint: relate antes de mudar o desenho.

- [ ] **Step 8: Commit**

```bash
git add stenust/src/app/model.rs stenust/src/app/message.rs stenust/src/app/update.rs stenust/tests/tea_transitions.rs
git commit -m "feat(app): hold search query and results in the model"
```

---

### Task 3: Mapeamento de teclas da busca

**Files:**
- Modify: `stenust/src/app/input.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `AppFlow::Searching(SearchState)` e as quatro mensagens de rolagem da Task 2
- Produces: `fn map_search_key(key: KeyEvent) -> Option<Message>` (privada) e o ramo novo em `map_key`

Esta task e a que corrige o beco sem saida: hoje `AppFlow::Searching` cai no `_ => map_menu_key(key)` de `input.rs:14`, onde `q` e `Esc` produzem `Message::Quit` e encerram o programa.

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/input_mapping.rs`:

```rust
fn searching_model() -> Model {
    Model {
        flow: AppFlow::Searching(stenust::app::model::SearchState::default()),
        ..Model::default()
    }
}

#[test]
fn esc_leaves_search_instead_of_quitting() {
    let model = searching_model();

    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}

#[test]
fn letters_are_typed_into_the_search_field_including_q() {
    let model = searching_model();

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
fn vertical_arrows_scroll_and_horizontal_arrows_move_the_cursor() {
    let model = searching_model();

    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::ScrollUp));
    assert_eq!(
        map_key(&model, key(KeyCode::Down)),
        Some(Message::ScrollDown)
    );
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
fn page_keys_scroll_by_a_page() {
    let model = searching_model();

    assert_eq!(
        map_key(&model, key(KeyCode::PageUp)),
        Some(Message::ScrollPageUp)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::PageDown)),
        Some(Message::ScrollPageDown)
    );
}

#[test]
fn search_editing_keys_are_forwarded_to_the_text_input() {
    let model = searching_model();

    assert_eq!(
        map_key(&model, key(KeyCode::Backspace)),
        Some(Message::EditInput(EditOp::Backspace))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Home)),
        Some(Message::EditInput(EditOp::Home))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::End)),
        Some(Message::EditInput(EditOp::End))
    );
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test input_mapping`
Expected: FAIL. `esc_leaves_search_instead_of_quitting` falha com `assertion 'left == right' failed: left: Some(Quit), right: Some(Cancel)`, e `letters_are_typed_into_the_search_field_including_q` falha do mesmo jeito para `q`.

- [ ] **Step 3: Implementar o mapeamento**

Em `stenust/src/app/input.rs`, acrescente o ramo em `map_key`:

```rust
    match model.flow {
        AppFlow::AddMenu { .. } => map_add_menu_key(key),
        AppFlow::AddingEntry(_) => map_add_entry_key(key),
        AppFlow::Searching(_) => map_search_key(key),
        _ => map_menu_key(key),
    }
```

E acrescente a funcao no fim do arquivo:

```rust
fn map_search_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Up => Some(Message::ScrollUp),
        KeyCode::Down => Some(Message::ScrollDown),
        KeyCode::PageUp => Some(Message::ScrollPageUp),
        KeyCode::PageDown => Some(Message::ScrollPageDown),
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

Nao existe atalho de `q` aqui de proposito: todo caractere pertence ao campo de texto, e `Esc` e a unica saida da tela.

- [ ] **Step 4: Rodar para ver passar**

Run: `cargo test --test input_mapping`
Expected: PASS.

- [ ] **Step 5: Confirmar a suite inteira e o lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/app/input.rs stenust/tests/input_mapping.rs
git commit -m "fix(input): stop q and esc from quitting the app during search"
```

---

### Task 4: Widget `ResultList`

**Files:**
- Modify: `stenust/src/domain/entry.rs` (recebe `quote`)
- Modify: `stenust/src/domain/dictionary.rs` (perde a `quote` local, passa a importar)
- Create: `stenust/src/ui/widgets/result_list.rs`
- Modify: `stenust/src/ui/widgets/mod.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `Dictionary::entries() -> &[Entry]`, `Theme { description, selected, normal }`
- Produces:
  - `pub fn quote(value: &str) -> String` em `domain::entry`
  - `pub struct ResultList<'a>` com `pub fn new(dictionary: &'a Dictionary, results: &'a [usize], scroll: usize, theme: &'a Theme) -> Self`, implementando `ratatui::widgets::Widget`

- [ ] **Step 1: Escrever os testes que falham**

Acrescente ao fim de `stenust/tests/ui_widgets.rs`:

```rust
fn render_result_list(
    dictionary: &Dictionary,
    results: &[usize],
    scroll: usize,
    width: u16,
    height: u16,
) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            f.render_widget(
                stenust::ui::widgets::result_list::ResultList::new(
                    dictionary, results, scroll, &theme,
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
fn result_list_renders_entries_in_json_style_without_a_trailing_comma() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 0, 40, 2);

    assert!(rows[0].contains(r#""KAT": "gato""#), "rows = {rows:?}");
    assert!(rows[0].ends_with(r#""gato""#), "rows = {rows:?}");
    assert!(rows[1].contains(r#""KATS": "gatos""#), "rows = {rows:?}");
}

#[test]
fn result_list_numbers_rows_from_the_second_file_line() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 0, 40, 2);

    assert!(rows[0].trim_start().starts_with("2 "), "rows = {rows:?}");
    assert!(rows[1].trim_start().starts_with("3 "), "rows = {rows:?}");
}

#[test]
fn result_list_skips_the_scrolled_rows() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 1, 40, 2);

    assert!(rows[0].contains(r#""KATS""#), "rows = {rows:?}");
    assert!(rows[1].is_empty(), "rows = {rows:?}");
}

#[test]
fn result_list_renders_only_the_filtered_indices() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos"), ("KAU", "cao")]);

    let rows = render_result_list(&dictionary, &[2], 0, 40, 2);

    assert!(rows[0].contains(r#""KAU": "cao""#), "rows = {rows:?}");
    assert!(rows[0].trim_start().starts_with("4 "), "rows = {rows:?}");
}

#[test]
fn result_list_escapes_quotes_inside_the_value() {
    let dictionary = Dictionary::from_pairs([("KWOT", "\"cita\"")]);

    let rows = render_result_list(&dictionary, &[0], 0, 40, 1);

    assert!(rows[0].contains(r#""\"cita\"""#), "rows = {rows:?}");
}

#[test]
fn result_list_reports_an_empty_result_set() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato")]);

    let rows = render_result_list(&dictionary, &[], 0, 40, 1);

    assert_eq!(rows[0], "nenhum resultado");
}
```

- [ ] **Step 2: Rodar para ver falhar**

Run: `cargo test --test ui_widgets`
Expected: FAIL na compilacao, com `could not find 'result_list' in 'widgets'`.

- [ ] **Step 3: Promover `quote` para `domain/entry.rs`**

Acrescente ao fim de `stenust/src/domain/entry.rs`:

```rust
pub fn quote(value: &str) -> String {
    serde_json::Value::String(value.to_string()).to_string()
}
```

Em `stenust/src/domain/dictionary.rs`, troque o import de `Entry`:

```rust
use crate::domain::entry::{Entry, quote};
```

E remova a funcao `quote` privada do fim do arquivo. `to_json` continua chamando `quote` sem mudanca, agora resolvendo para a versao de `entry`.

- [ ] **Step 4: Criar o widget**

Crie `stenust/src/ui/widgets/result_list.rs`:

```rust
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::domain::dictionary::Dictionary;
use crate::domain::entry::quote;
use crate::ui::theme::Theme;

pub struct ResultList<'a> {
    dictionary: &'a Dictionary,
    results: &'a [usize],
    scroll: usize,
    theme: &'a Theme,
}

impl<'a> ResultList<'a> {
    pub fn new(
        dictionary: &'a Dictionary,
        results: &'a [usize],
        scroll: usize,
        theme: &'a Theme,
    ) -> Self {
        Self {
            dictionary,
            results,
            scroll,
            theme,
        }
    }
}

impl Widget for ResultList<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if self.results.is_empty() {
            Paragraph::new(Line::styled("nenhum resultado", self.theme.description))
                .render(area, buf);
            return;
        }

        let entries = self.dictionary.entries();
        let start = self.scroll.min(self.results.len());
        let end = start.saturating_add(area.height as usize).min(self.results.len());

        let lines: Vec<Line> = self.results[start..end]
            .iter()
            .filter_map(|&index| entries.get(index).map(|entry| (index, entry)))
            .map(|(index, entry)| {
                Line::from(vec![
                    Span::styled(format!("{:>5} ", index + 2), self.theme.description),
                    Span::styled("│ ", self.theme.description),
                    Span::styled(quote(&entry.steno), self.theme.selected),
                    Span::styled(": ", self.theme.description),
                    Span::styled(quote(&entry.translation), self.theme.normal),
                ])
            })
            .collect();

        Paragraph::new(lines).render(area, buf);
    }
}
```

O `start` e limitado dentro do widget alem de ja ser limitado no `update`, porque um widget que entra em panico com offset fora do intervalo transforma um erro de estado num crash da TUI inteira.

- [ ] **Step 5: Exportar o modulo**

Em `stenust/src/ui/widgets/mod.rs`:

```rust
pub mod footer;
pub mod menu;
pub mod result_list;
pub mod text_input;
pub mod title_banner;
```

- [ ] **Step 6: Rodar para ver passar**

Run: `cargo test --test ui_widgets`
Expected: PASS.

- [ ] **Step 7: Confirmar a suite inteira e o lint**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde. Em especial, `dictionary_io` continua passando: a mudanca de `quote` e so de localizacao, o formato de saida nao muda.

- [ ] **Step 8: Commit**

```bash
git add stenust/src/domain/entry.rs stenust/src/domain/dictionary.rs stenust/src/ui/widgets/result_list.rs stenust/src/ui/widgets/mod.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): render dictionary search results in json style"
```

---

### Task 5: Tela de busca e ligacao na view

**Files:**
- Create: `stenust/src/ui/screens/search.rs`
- Modify: `stenust/src/ui/screens/mod.rs`
- Modify: `stenust/src/ui/view.rs`

**Interfaces:**
- Consumes: `ResultList::new` da Task 4; `SearchState` da Task 2; `TextInput`, `InputVisual` e `cursor_position` de `ui::widgets::text_input`
- Produces: `pub fn render(model: &Model, theme: &Theme, frame: &mut Frame)` em `ui::screens::search`

- [ ] **Step 1: Criar a tela**

Crie `stenust/src/ui/screens/search.rs`:

```rust
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::result_list::ResultList;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};

const INDENT: u16 = 6;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::Searching(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        input_area,
        count_area,
        _gap,
        list_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let input_inner = indent(input_area);
    let count_inner = indent(count_area);
    let list_inner = indent(list_area);
    let hint_inner = indent(hint_area);

    frame.render_widget(
        TextInput::new(&state.query, "buscar", InputVisual::Focused, theme),
        input_inner,
    );

    let noun = if state.results.len() == 1 {
        "resultado"
    } else {
        "resultados"
    };
    frame.render_widget(
        Paragraph::new(Line::styled(
            format!("{} {noun}", state.results.len()),
            theme.description,
        )),
        count_inner,
    );

    frame.render_widget(
        ResultList::new(&model.dictionary, &state.results, state.scroll, theme),
        list_inner,
    );

    frame.render_widget(
        Paragraph::new(Line::styled("Voltar: <Esc>   Rolar: <setas>", theme.link)),
        hint_inner,
    );

    let (cx, cy) = cursor_position(input_inner, &state.query);
    frame.set_cursor_position((cx, cy));
}

fn indent(area: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let [_left, inner] =
        Layout::horizontal([Constraint::Length(INDENT), Constraint::Min(0)]).areas(area);
    inner
}
```

- [ ] **Step 2: Exportar o modulo**

Em `stenust/src/ui/screens/mod.rs`:

```rust
pub mod add_entry;
pub mod add_menu;
pub mod main_menu;
pub mod search;
```

- [ ] **Step 3: Ligar na view**

Em `stenust/src/ui/view.rs`, troque o import e acrescente o ramo:

```rust
use crate::ui::screens::{add_entry, add_menu, main_menu, search};
```

```rust
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        AppFlow::AddMenu { .. } => add_menu::render(model, &theme, frame),
        AppFlow::AddingEntry(_) => add_entry::render(model, &theme, frame),
        AppFlow::Searching(_) => search::render(model, &theme, frame),
        _ => placeholder(frame),
    }
```

O `placeholder` continua existindo, agora servindo somente a `ResolvingConflict`.

- [ ] **Step 4: Compilar e rodar a suite**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: tudo verde.

- [ ] **Step 5: Verificacao manual na TUI**

Testes de render nao pegam erro de layout. Rode o app contra o dicionario real:

Run: `cargo run -- ../docs/example_dict.json`

Confirme, um a um:

1. No menu principal, descer ate `buscar` e apertar Enter abre a tela.
2. A lista ja aparece cheia, sem digitar nada, e o contador mostra `2038 resultados`.
3. Digitar `distancia` filtra em tempo real e traz tanto `distancia` quanto `distância`.
4. Digitar `{^` traz as entradas de operador Plover.
5. Digitar `:` traz somente `{PLOVER:...}` e afins, nao a lista inteira.
6. Setas para cima e para baixo rolam a lista; setas laterais movem o cursor dentro do campo, sem rolar.
7. Digitar `q` escreve a letra no campo em vez de fechar o programa.
8. `Esc` volta ao menu principal com o programa ainda rodando.
9. O numero de linha exibido bate com o arquivo: abra `docs/example_dict.json` num editor e confira uma entrada qualquer.

Se qualquer item falhar, pare e relate antes de commitar.

- [ ] **Step 6: Commit**

```bash
git add stenust/src/ui/screens/search.rs stenust/src/ui/screens/mod.rs stenust/src/ui/view.rs
git commit -m "feat(ui): add the dictionary search screen"
```

---

## Verificacao final

- [ ] **Suite completa e limpa**

Run: `cargo test && cargo clippy -- -D warnings && cargo fmt --check`
Expected: verde. A contagem de testes `ignored` deve ter caido de 16 para 12: os quatro de `search.rs` sairam do `#[ignore]`, e os de `conjugation`, `pluralization` e `steno_representation` continuam marcados.

- [ ] **Confirmar que os orfaos sumiram**

Run: `grep -rn "search_query\|UpdateSearchQuery" stenust/src stenust/tests`
Expected: nenhuma ocorrencia.

- [ ] **Confirmar que o beco sem saida fechou**

Run: `grep -n "Searching" stenust/src/ui/view.rs stenust/src/app/input.rs`
Expected: uma ocorrencia em cada, nenhuma delas caindo em ramo `_`.
