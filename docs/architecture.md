# Stenust - Arquitetura

**Status:** Arquitetura almejada (alvo). Descreve a estrutura para onde o codigo
evolui, nem todos os modulos existem ainda.

---

## 1. Padrao arquitetural

A aplicacao adota **The Elm Architecture (TEA)**, modelada como uma **Maquina de
Estados Finitos (FSM)**. O fluxo de dados e unidirecional:

```
evento do terminal -> Message -> update(Model, Message) -> Model' -> view(&Model') -> tela
```

- **Estado global centralizado:** um unico `Model` descreve toda a aplicacao.
- **`update` puro:** funcao sem efeitos colaterais que recebe `Model` e `Message`
  e devolve o proximo `Model`. E o coracao testavel do sistema.
- **`view` puro:** funcao que recebe `&Model` e desenha, sem mutar estado.
- **Reatividade:** deteccao de conflito e filtragem de busca acontecem dentro do
  `update`, de forma incremental a cada `Message`, nunca sob demanda.

---

## 2. Camadas

```
+--------------------------------------------------------------+
| bin :: main                                                  |
|   ciclo de vida do terminal (init/restore) + loop de eventos |
|   (sem regra de negocio, sem render proprio)                 |
+----------------------------+---------------------------------+
                             |
        +--------------------+--------------------+
        |                    |                    |
        v                    v                    v
+----------------+   +----------------+   +----------------------+
| lib :: app     |   | lib :: ui      |   | lib :: domain        |
| model          |   | theme          |   | dictionary, entry    |
| message        |   | widgets/       |   | steno, conflict      |
| update (puro)  |   | screens/       |   | conjugation          |
| input          |   | view           |   | pluralize, search    |
+----------------+   +----------------+   +----------------------+
```

| Camada | Responsabilidade | Pode depender de |
|--------|------------------|------------------|
| `domain` | Regras puras de estenotipia: dicionario, esteno, conflito, conjugacao, busca. Nao conhece UI nem TEA. | nada interno |
| `app` | `Model` (estado), `Message` (eventos), `update` (reducer puro), `input` (tecla -> `Message`), `text_input` (campo de texto editavel puro). | `domain` |
| `ui` | `Theme`, widgets reutilizaveis, telas (`screens/`) e o despacho `view`. Le `&Model`, nunca o muta. | `app`, `domain` |
| `bin` | Inicializa o terminal, roda o loop (draw, poll, map, update). | `app`, `ui` |

**Regra de ouro:** dependencias apontam para dentro. `domain` nunca importa `ui`.
`update` nunca toca no terminal. `view` nunca muta o `Model`.

---

## 3. Fluxo de dados em detalhe

1. `bin::main` desenha a tela chamando `ui::view(&model, frame)`.
2. `bin::main` faz poll de um evento crossterm.
3. `app::input::map_key(&model, key)` traduz a tecla em `Option<Message>`,
   considerando o estado atual (`AppFlow`). Mapear teclas e logica pura e testavel,
   por isso vive na lib, nao no bin.
4. Se houve `Message`, `app::update(model, message)` produz o proximo `Model`.
5. Volta ao passo 1 ate `running_state == Done`.

---

## 4. Estado e FSM

O `Model` carrega o estado global; `AppFlow` e a maquina de estados que diz em qual
tela/fluxo a aplicacao esta:

```
AppFlow::Browsing            (home / menu principal)
AppFlow::AddMenu { .. }      (escolha de categoria: verbo, substantivo, voltar, sair)
AppFlow::AddingEntry(..)     (entrada base esteno/palavra; futuro: flexoes/pluralizacao)
AppFlow::ResolvingConflict
AppFlow::Searching
```

Transicoes sao sempre efetuadas pelo `update` em resposta a uma `Message`. Estado
local de uma tela (ex.: indice da flexao atual) mora dentro da variante de `AppFlow`
correspondente; estado compartilhado (dicionario, conflitos) mora direto no `Model`.

---

## 5. Modelo de componentes da UI

A UI separa **widgets reutilizaveis** de **telas**:

- **`ui/theme.rs`** - `Theme`: fonte unica de estilo (cores e `Style` nomeados).
  Trocar a aparencia da aplicacao inteira e mudar um lugar so. Nenhum widget
  hardcoda cor.
- **`ui/widgets/`** - pecas sem estado proprio, reutilizadas entre telas. Cada uma
  recebe os dados que precisa + `&Theme` e implementa `Widget` (ou expoe uma funcao
  de render). Ex.: `TitleBanner`, `Menu`, `Footer`, `TextInput`, e futuramente
  `SuggestionPicker`.
- **`ui/screens/`** - uma tela por modulo. Compoe widgets dentro de um `Layout` e le
  o `&Model`. Ex.: `main_menu`, `add_menu`, `add`, `add_variation`.
- **`ui/view.rs`** - despacha para a tela certa conforme `model.flow`.

**TEA e selecao:** widgets de selecao (menu, seletor de sugestao) sao desenhados a
partir de um indice que vive no `Model`, nao em estado interno do widget. Isso mantem
o `view` puro e a selecao testavel pelo `update`.

---

## 6. Convencoes de UI

- **Sem borda externa:** layout limpo sobre fundo preto, fiel ao design refinado.
- **Versao dinamica:** o rodape le a versao de `env!("CARGO_PKG_VERSION")`.
- **Arte do titulo:** lida de `stenust.txt` (arte ascii em blocos), renderizada na
  cor de destaque do tema.

---

## 7. Estrategia de testes

| Alvo | Como |
|------|------|
| `update` (TEA) | Testes de transicao: dado `Model` + `Message`, asserta o proximo `Model`. Puros, rapidos, sem terminal. |
| `input` | Mapeia tecla -> `Message` esperada por estado. |
| `domain` | Testes unitarios das regras (conflito, conjugacao, esteno reduzido, busca). |
| widgets `ui` | Render contra `ratatui::backend::TestBackend`, assertando o `Buffer` resultante (simbolo de selecao, cor do item ativo, etc.). |

Cobertura por testes e obrigatoria para os modulos criticos (RNF / secao 4.3 dos
requisitos).

---

## 8. Dependencias principais

| Biblioteca | Finalidade |
|------------|------------|
| `ratatui` (0.30) | Render da TUI |
| `crossterm` (0.29) | Backend de terminal e eventos |
| `serde` / `serde_json` | I/O do dicionario JSON (Plover), preservando ordem |
| `color-eyre` | Relatorio de erros em desenvolvimento |
