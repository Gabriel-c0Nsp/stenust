# Spec: Fluxo add (add_menu + tela base) + conflito reativo

**Data:** 2026-06-24
**Branch de trabalho:** `feat/tui-add-entry` (merge em `feat/tui-views`)
**Arquitetura de referencia:** `docs/architecture.md`
**Requisitos:** RF-01 (adicao de entrada), RF-02.2 (aviso de conflito), RNF-01 (conflito reativo)

---

## 1. Objetivo

Entregar a entrada do fluxo de adicao do figma/excalidraw: a tela de escolha de
categoria (`add_menu`) e a tela base de input esteno/palavra (`add`), com deteccao de
conflito reativa enquanto o usuario digita. No caminho, criar o widget reutilizavel
`TextInput` (campo de texto editavel, estilo editor de linha) que as proximas telas
(variation, busca) vao reusar.

## 2. Escopo

Dentro:
- `TextInput`: tipo de estado puro (`value` + `cursor`) com operacoes de edicao
  testaveis, e o widget que o desenha.
- Tela `add_menu` (verbo/substantivo/voltar/sair), reusando `TitleBanner`/`Menu`/`Footer`.
- Tela `add` base: dois `TextInput` (esteno, palavra), Tab alterna foco, Esc aborta.
- Deteccao de conflito reativa inline na tela base (RNF-01, RF-02.2).
- `ConfirmEntry` passa a bloquear a insercao quando ha conflito.
- Extensoes minimas e necessarias do TEA (model/message/update/input).
- Testes: `TextInput` (unit), TEA, input mapping, widgets via `TestBackend`.

Fora (fatias/branches futuras):
- `add_variation` (wizard de flexao verbal / pluralizacao com seletor de duas colunas)
  - depende dos engines `conjugation` e `pluralize`, ainda RED.
- Resolucao recursiva de conflito (RF-02.4 a .7) e edicao via `$EDITOR` (RF-02.6).
- Busca real (RF-03).

## 3. Maquina de estados (extensao)

```
Browsing (main_menu)
   | "adicionar" (MenuActivate idx 0)
   v
AddMenu { selection }            itens: verbo, substantivo, voltar, sair
   | "verbo"/"substantivo"           | "voltar"        | "sair"
   v                                 v                 v
AddingEntry(AddEntryState)        Browsing           Quit
   (category = Verb/Noun)
   |  Esc -> AddMenu
   |  Enter:
   |     conflito  -> registra conflito, permanece em AddingEntry (bloqueia)
   |     sem conflito -> insere no dicionario, volta para AddMenu { selection: 0 }
```

- `AddMenu` guarda sua propria `selection` dentro da variante (escopado a tela; evita o
  acoplamento top-level apontado no review do main_menu).
- Apos confirmar sem conflito, volta a `AddMenu` (para adicionar outra). Futuro: ira para
  `add_variation`.

## 4. Componentes

### 4.1 `app::text_input::TextInput` (estado puro, reutilizavel)
```
pub struct TextInput { value: String, cursor: usize }  // cursor = indice de CHAR (0..=chars)
```
- `TextInput::new(impl Into<String>)` cria com cursor ao fim.
- `value(&self) -> &str`, `cursor(&self) -> usize`, `char_count(&self) -> usize`.
- `cursor_byte(&self) -> usize`: offset de byte do cursor (para fatiar na renderizacao).
- Operacoes (mutam value/cursor, todas puras e testaveis):
  - `insert(c: char)`: insere no cursor, cursor += 1.
  - `backspace()`: remove char antes do cursor (se cursor > 0), cursor -= 1.
  - `delete()`: remove char no cursor (se cursor < char_count).
  - `left()`/`right()`/`home()`/`end()`: movem o cursor (saturando nos limites).
- `Default` = vazio, cursor 0.

`EditOp` (em `message.rs` ou junto ao `TextInput`):
```
pub enum EditOp { Insert(char), Backspace, Delete, Left, Right, Home, End }
```
`TextInput::apply(&mut self, op: EditOp)` despacha para o metodo correspondente.

### 4.2 `ui::widgets::text_input::TextInput<'a>` (widget)
- Desenha um `Block` com borda (label como titulo) e o `value` dentro.
- Estado visual `InputVisual { Idle, Focused, Conflict }` define a cor da borda via
  `Theme`: Idle = `normal`, Focused = `selected` (verde), Conflict = `conflict`
  (vermelho, novo campo do Theme, ver 5.6). Recebe `&TextInput` (estado) + label +
  visual + `&Theme`.
- O widget NAO posiciona o cursor do terminal (so a `Frame` pode). A tela calcula a
  posicao do cursor do campo focado e chama `frame.set_cursor_position`.

### 4.3 `ui::screens::add_menu`
- `render(model, theme, frame)`. Mesmo layout do `main_menu` (titulo, menu indentado,
  footer). `menu_items()` pub: `verbo` (desc "adicione incrementalmente flexoes
  verbais"), `substantivo`, `voltar`, `sair`. Le a `selection` de `AppFlow::AddMenu`.

### 4.4 `ui::screens::add_entry`
- `render(model, theme, frame)`. Le o `AddEntryState` de `AppFlow::AddingEntry`.
- Layout: `TitleBanner` no topo; dois `TextInput` na faixa inferior, lado a lado
  (esteno a esquerda, palavra a direita), via `Layout::horizontal`; hint
  "Abortar: <Esc>" abaixo. (Sem borda externa; estilo limpo.)
- Foco: `state.focused` (Steno|Translation) define qual campo recebe visual Focused e
  onde o cursor do terminal e posicionado.
- Conflito reativo (RNF-01): a tela chama
  `detect_conflict(&model.dictionary, state.steno.value(), state.translation.value())`.
  Se `Some(conflict)`: o campo esteno recebe visual `Conflict` (borda vermelha) e uma
  linha acima dos inputs mostra `"<esteno> = <conflict.existing_translation>
  (conflitando...)"`. Sem submit explicito.
- Cor de conflito: adicionar ao `Theme` um campo `conflict` (vermelho, ex.:
  `Rgb(248, 113, 107)`). (Hoje o `Theme` tem title/selected/description/normal/footer/link.)

## 5. Mudancas no TEA

### 5.1 `app/model.rs`
- `enum AddField { #[default] Steno, Translation }`.
- `AddEntryState`: `steno`/`translation` passam de `String` para `TextInput`; novo campo
  `focused: AddField`. Mantem `category: Option<WordCategory>` e `flexao_index: usize`.
  Continua `#[derive(... Default)]` (TextInput e AddField sao `Default`).
- `AppFlow`: nova variante `AddMenu { selection: usize }`.

### 5.2 `app/message.rs`
- Novas: `EditInput(EditOp)`, `ToggleField`.
- `StartAddEntry` passa a significar "abrir o fluxo add" -> `AppFlow::AddMenu { selection: 0 }`.
- Mantem `InputSteno(String)`/`InputTranslation(String)` (setam o `value` do campo +
  cursor ao fim; uteis para preenchimento por sugestao no futuro e cobertos por teste).
- Mantem `SelectCategory`, `AdvanceFlexao`, `SkipFlexao` (uso futuro no variation).

### 5.3 `app/update.rs`
- `StartAddEntry` -> `flow = AddMenu { selection: 0 }`.
- `MenuUp`/`MenuDown`: alem de `Browsing` (usa `model.menu_selection`, `MENU_LEN`),
  tratam `AddMenu { selection }` com wraparound sobre `ADD_MENU_LEN = 4`.
- `MenuActivate` em `AddMenu`: `0` -> `AddingEntry(AddEntryState { category: Some(Verb),
  ..default })`; `1` -> idem com `Some(Noun)`; `2` -> `Browsing`; `3` -> `Quit` (Done);
  `_` -> no-op.
- `EditInput(op)`: aplica `op` ao `TextInput` do campo focado em `AddingEntry`
  (`match state.focused`).
- `ToggleField`: alterna `state.focused` (Steno <-> Translation) em `AddingEntry`.
- `InputSteno(v)`/`InputTranslation(v)`: `state.<campo> = TextInput::new(v)`.
- `ConfirmEntry` (refinado): em `AddingEntry`, calcula
  `detect_conflict(dict, steno.value(), translation.value())`:
  - `Some(c)` -> `model.conflicts = vec![c]`; permanece em `AddingEntry` (bloqueia insercao).
  - `None` -> `model.conflicts.clear()`; `dict.insert(steno, translation)`;
    `flow = AddMenu { selection: 0 }`.
- `Cancel`: `AddingEntry` -> `AddMenu { selection: 0 }`; `AddMenu` -> `Browsing`;
  `Searching` -> `Browsing` (inalterado).
- `ADD_MENU_LEN: usize = 4` (pub, com teste de guarda contra `add_menu::menu_items().len()`).

### 5.4 `app/input.rs`
Reestruturar para casar por fluxo (corrige o `'q'` global que hoje viraria "quit"
dentro de um campo de texto):
- `Browsing`: `q`/`Esc` -> `Quit`; setas/`jk` -> `MenuUp`/`MenuDown`; `Enter` ->
  `MenuActivate`. (Inalterado; testes de Browsing seguem validos.)
- `AddMenu`: setas/`jk` -> `MenuUp`/`MenuDown`; `Enter` -> `MenuActivate`; `Esc` ->
  `Cancel`; `q` -> `Quit` (contexto de menu, sem entrada de texto).
- `AddingEntry`: `Char(c)` -> `EditInput(Insert(c))` (incluindo `'q'`); `Backspace` ->
  `EditInput(Backspace)`; `Delete` -> `EditInput(Delete)`; `Left`/`Right`/`Home`/`End`
  -> `EditInput(...)`; `Tab` -> `ToggleField`; `Enter` -> `ConfirmEntry`; `Esc` ->
  `Cancel`.

### 5.5 `ui/view.rs`
- Despacho passa a cobrir: `Browsing` -> `main_menu`; `AddMenu { .. }` -> `add_menu`;
  `AddingEntry(_)` -> `add_entry`; demais -> placeholder.

### 5.6 `ui/theme.rs`
- Adicionar `pub conflict: Style` (vermelho) ao `Theme` e ao `Default`.

## 6. Evolucao dos testes TEA existentes

O esqueleto `tests/tea_transitions.rs` codificava o fluxo antigo (adicionar ->
AddingEntry direto). Com a insercao do `AddMenu`, alguns testes mudam de forma
deliberada (comportamento novo), preservando a intencao onde ainda se aplica:
- `activating_adicionar_enters_the_add_flow`: asserir `AppFlow::AddMenu { .. }` em vez de
  `AddingEntry`.
- `start_add_entry_transitions_into_the_adding_flow`: asserir `AppFlow::AddMenu { .. }`.
- `selecting_the_verb_category_is_recorded`: reescrever para o caminho real - a partir de
  `AddMenu { selection: 0 }`, `MenuActivate` -> `AddingEntry` com `category == Some(Verb)`.
- `typing_steno_updates_the_add_entry_state`: asserir `state.steno.value() == "KAT"`.
- `confirm_entry_inserts_into_the_dictionary` e
  `confirm_entry_runs_reactive_conflict_detection`: construir os campos com
  `TextInput::new("...")` em vez de `String`. As assercoes (dicionario inserido /
  `conflicts` nao-vazio) permanecem.
- `skip_flexao_advances_the_pipeline_without_inserting`, `cancel_returns_to_browsing`,
  `quit_message_stops_the_run_loop`, navegacao de menu, guarda do main menu: inalterados.

## 7. Testes novos

| Arquivo | Cobre |
|---------|-------|
| `tests/text_input.rs` (novo) | `TextInput` ops: insert no meio, backspace, delete, left/right/home/end nos limites, cursor_byte com acento (unicode). |
| `tests/tea_transitions.rs` (estender) | `AddMenu` nav + wraparound; `MenuActivate` em cada indice do add_menu; `EditInput` edita o campo focado; `ToggleField` alterna; `ConfirmEntry` bloqueia em conflito (nao insere, registra) e insere + volta a AddMenu sem conflito. |
| `tests/input_mapping.rs` (estender) | `AddMenu`: setas/Enter/Esc. `AddingEntry`: `Char('q')` -> `EditInput(Insert('q'))` (nao Quit), Backspace/setas/Tab/Enter/Esc. |
| `tests/ui_widgets.rs` (estender) | `TextInput` widget: borda muda por `InputVisual`. `add_menu` e `add_entry` via `TestBackend`: campos, foco, e a linha "(conflitando...)" quando o esteno ja existe. Guarda `add_menu::menu_items().len() == ADD_MENU_LEN`. |

## 8. Criterios de aceite

- Suites em escopo verdes: `tea_transitions`, `conflict_detection`, `input_mapping`,
  `text_input`, `ui_widgets`. (Suites do engine `conjugation`/`pluralize`/`search`/
  `steno_representation`/`dictionary_io` seguem RED de proposito.)
- `cargo run`: `adicionar` abre o add_menu; escolher verbo/substantivo abre a tela base;
  digitar no esteno/palavra funciona com cursor; Tab alterna; um esteno ja existente
  mostra "(conflitando...)" e bloqueia o confirm; Esc volta; sem conflito, Enter insere e
  volta ao add_menu. (Verificacao visual manual feita pelo usuario.)
- `cargo clippy --all-targets -- -D warnings` limpo; `cargo fmt` aplicado.
- Sem em-dash em codigo/comentarios; codigo autoexplicativo.

## 9. Integracao

Com as suites em escopo verdes e verificacao manual ok, `feat/tui-add-entry` faz merge em
`feat/tui-views`. As proximas telas (`add_variation`, busca) saem de `feat/tui-views`,
reusando `TextInput`, `Menu`, `TitleBanner`, `Footer`.
