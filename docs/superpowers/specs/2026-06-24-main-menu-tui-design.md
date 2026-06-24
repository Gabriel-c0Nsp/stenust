# Spec: Tela principal (main_menu) + fundacao da UI

**Data:** 2026-06-24
**Branch de trabalho:** `feat/tui-main-menu` (merge em `feat/tui-views`)
**Arquitetura de referencia:** `docs/architecture.md`

---

## 1. Objetivo

Entregar a primeira tela funcional do Stenust (o menu principal do figma refinado) e,
no processo, estabelecer a fundacao reutilizavel da UI (camada `ui` na lib, `Theme`,
widgets base) sobre a qual as proximas telas (`add_menu`, `add`, `add_variation`,
conflito) serao construidas em branches seguintes.

## 2. Escopo

Dentro:
- Mover a camada `ui` do bin para a lib (`src/ui/`), testavel e reutilizavel.
- `Theme` como fonte unica de estilo.
- Widgets reutilizaveis: `TitleBanner`, `Menu`, `Footer`.
- Tela `main_menu` compondo os tres widgets, fiel ao figma (sem borda).
- Mudancas minimas no TEA para navegar e ativar o menu.
- `app::input` (tecla -> `Message`) testavel.
- `main.rs` reduzido ao ciclo de vida + loop.
- Testes: TEA do menu, `input`, e render dos widgets via `TestBackend`.

Fora (branches futuras): `add_menu` e demais telas, `TextInput`,
`SuggestionPicker`, fluxo de conflito, busca real, integracao com o engine de
conjugacao/pluralizacao.

## 3. Layout alvo (figma, sem borda)

```
            <arte STENUST em blocos, coral, centralizada>


   > adicionar    adicione novas palavras ao dicionario
     buscar
     sair


                       considere deixar uma estrela :)   Gabriel-c0Nsp   v0.1
```

- Fundo preto, sem `Block` de borda.
- Titulo centralizado horizontalmente, proximo ao topo.
- Menu alinhado a esquerda com indentacao, na faixa vertical central.
- A descricao aparece **somente** na linha do item selecionado, a direita dele, dim.
- Rodape na ultima linha, alinhado a direita.

## 4. Componentes

### 4.1 `ui/theme.rs`
`struct Theme` com `Style`/`Color` nomeados. Valores iniciais (ajustaveis num so lugar):

| Campo | Cor | Uso |
|-------|-----|-----|
| `title` | coral `Rgb(255, 122, 92)` | arte STENUST |
| `selected` | verde `Rgb(74, 222, 128)` | item ativo + simbolo `>` |
| `description` | cinza `Rgb(156, 163, 175)` | descricao do item ativo |
| `normal` | branco/default | itens nao selecionados |
| `footer` | cinza claro `Rgb(209, 213, 219)` | texto do rodape |
| `link` | azul `Rgb(96, 165, 250)` sublinhado | usuario no rodape |

`Theme::default()` devolve esse conjunto. Nenhum widget hardcoda cor; todos recebem
`&Theme`.

### 4.2 `ui/widgets/title_banner.rs`
- `TitleBanner` renderiza a arte ascii de `stenust.txt` na cor `theme.title`,
  centralizada na largura disponivel.
- A arte e embutida no binario com `include_str!` (caminho relativo ao crate), para
  nao depender do diretorio de execucao.

### 4.3 `ui/widgets/menu.rs`
Widget de menu selecionavel, reutilizavel (sera reusado no `add_menu`).

- `struct MenuItem { label: String, description: Option<String> }`.
- `struct Menu<'a> { items: &'a [MenuItem], selected: usize, theme: &'a Theme }`,
  implementa `Widget`.
- Render: para cada item, uma `Line`:
  - prefixo `"> "` em `theme.selected` se ativo, senao `"  "`;
  - `label` em `theme.selected` se ativo, senao `theme.normal`;
  - se ativo e tem `description`: spans extras com um gap + a descricao em
    `theme.description`, na mesma linha.

### 4.4 `ui/widgets/footer.rs`
- `Footer` renderiza, alinhado a direita: `considere deixar uma estrela :)` +
  usuario `Gabriel-c0Nsp` (estilo `theme.link`) + `v{CARGO_PKG_VERSION}`.
- Versao via `env!("CARGO_PKG_VERSION")` (exibida como `v0.1.0`).

### 4.5 `ui/screens/main_menu.rs`
- `fn render(model: &Model, theme: &Theme, frame: &mut Frame)`.
- `Layout` vertical dividindo a area em: titulo (altura da arte), espacador,
  faixa do menu (com `Layout`/margem horizontal para indentar), espacador, rodape
  (1 linha).
- Le `model.menu_selection` para o indice ativo. Itens fixos:
  `adicionar` (desc "adicione novas palavras ao dicionario"), `buscar`, `sair`.

### 4.6 `ui/view.rs`
- `fn view(model: &Model, frame: &mut Frame)` faz `match model.flow` e despacha.
  Nesta branch, `AppFlow::Browsing => main_menu::render(...)`. Demais variantes:
  placeholder temporario ate suas branches.

## 5. Mudancas no TEA

Sem quebrar os 9 testes existentes em `tests/tea_transitions.rs`
(`AppFlow::Browsing` permanece variante unit).

### 5.1 `app/model.rs`
- Novo campo `pub menu_selection: usize` em `Model` (default `0`).

### 5.2 `app/message.rs`
- Novas variantes: `MenuUp`, `MenuDown`, `MenuActivate`.

### 5.3 `app/update.rs`
- `MenuUp` / `MenuDown`: ajustam `menu_selection` com wraparound sobre 3 itens,
  apenas quando `flow == Browsing`.
- `MenuActivate` (em `Browsing`): despacha conforme o indice, reusando a logica das
  mensagens ja existentes:
  - `0` -> mesmo efeito de `StartAddEntry` (flow vira `AddingEntry`);
  - `1` -> mesmo efeito de `StartSearch` (flow vira `Searching`);
  - `2` -> mesmo efeito de `Quit` (`running_state = Done`).
- As mensagens `StartAddEntry`, `StartSearch`, `Quit`, `Cancel`, etc. continuam
  validas e cobertas pelos testes atuais.

### 5.4 `app/input.rs` (novo)
- `fn map_key(model: &Model, key: KeyEvent) -> Option<Message>`.
- Em `Browsing`: `Up`/`k` -> `MenuUp`; `Down`/`j` -> `MenuDown`;
  `Enter` -> `MenuActivate`; `q`/`Esc` -> `Quit`.

### 5.5 `lib.rs`
- `pub mod ui;` (UI passa a fazer parte da lib).

### 5.6 `bin/main.rs`
- Remove `mod ui;` local; passa a usar `stenust::ui::view` e
  `stenust::app::input::map_key`.
- Loop: `draw(view)` -> `poll`/`read` -> `map_key` -> `update`. Sem regra de negocio.

## 6. Testes a escrever

| Arquivo | Cobre |
|---------|-------|
| `tests/tea_transitions.rs` (estender) | `MenuDown`/`MenuUp` movem com wraparound; `MenuActivate` em 0/1/2 leva a `AddingEntry`/`Searching`/`Done`. |
| `tests/input_mapping.rs` (novo) | `map_key` em `Browsing` para cada tecla relevante. |
| `tests/ui_widgets.rs` (novo) | `Menu` via `TestBackend`: `>` na linha selecionada; descricao so na ativa. `Footer` contem versao e usuario. |

Nomes de binario/teste evitam `update`/`setup`/`install`/`patch` (erro OS 740 no
Windows, ver memoria do projeto).

## 7. Criterios de aceite

- `cargo test` verde, incluindo os 9 testes de TEA preexistentes + os novos.
- `cargo run` mostra o menu principal fiel ao figma: titulo coral, `adicionar`
  verde com descricao, navegacao por setas/jk com wraparound, `Enter` ativa,
  `q`/`Esc` sai.
- `cargo clippy` sem warnings; `cargo fmt` aplicado.
- Sem em-dashes em codigo/comentarios; codigo autoexplicativo, sem comentarios
  redundantes.

## 8. Integracao

Ao concluir e com testes verdes, `feat/tui-main-menu` faz merge em `feat/tui-views`
(branch integradora do epico de views). Futuras telas saem de `feat/tui-views` em
branches proprias.
