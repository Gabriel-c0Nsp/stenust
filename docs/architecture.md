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
|   boot (config -> dicionario) + ciclo de vida do terminal    |
|   + loop de eventos + execucao de Effect                     |
|   (sem regra de negocio, sem render proprio)                 |
+----------------------------+---------------------------------+
                             |
    +-------------------+----+-----+-------------------+
    |                   |          |                   |
    v                   v          v                   v
+--------------+ +------------+ +----------------+ +--------------+
| lib :: app   | | lib :: ui  | | lib :: domain  | | lib::config  |
| model        | | theme      | | dictionary     | | Config       |
| message      | | widgets/   | | entry, steno   | | resolucao do |
| update(puro) | | screens/   | | conflict       | | dicionario   |
| effect       | | view       | | conjugation    | | ativo        |
| input        | |            | | pluralize      | |              |
| text_input   | |            | | search         | |              |
+--------------+ +------------+ +----------------+ +--------------+
```

| Camada | Responsabilidade | Pode depender de |
|--------|------------------|------------------|
| `domain` | Regras de estenotipia: dicionario (inclui leitura e escrita atomica em disco via `tempfile`), esteno, conflito, conjugacao, busca. Nao conhece UI nem TEA; quem decide quando o I/O acontece continua sendo o `bin`, via `Effect` (secao 6). | nada interno |
| `app` | `Model` (estado), `Message` (eventos), `update` (reducer puro), `effect` (descricao de I/O), `input` (tecla -> `Message`), `text_input` (campo de texto editavel puro). | `domain` |
| `config` | Le o TOML de configuracao e resolve o dicionario ativo (argumento de CLI sobre config). Wiring da aplicacao, nao regra de estenotipia. | nada interno |
| `ui` | `Theme`, widgets reutilizaveis, telas (`screens/`) e o despacho `view`. Le `&Model`, nunca o muta. | `app`, `domain` |
| `bin` | Resolve e abre o dicionario no boot, inicializa o terminal, roda o loop (draw, poll, map, update) e executa os `Effect` devolvidos pelo `update` (I/O de disco). | `app`, `ui`, `domain`, `config` |

**Regra de ouro:** dependencias apontam para dentro. `domain` nunca importa `ui`.
`update` nunca toca no terminal. `view` nunca muta o `Model`.

---

## 3. Fluxo de dados em detalhe

1. `bin::main` desenha a tela chamando `ui::view(&model, frame)`.
2. `bin::main` faz poll de um evento crossterm.
3. `app::input::map_key(&model, key)` traduz a tecla em `Option<Message>`,
   considerando o estado atual (`AppFlow`). Mapear teclas e logica pura e testavel,
   por isso vive na lib, nao no bin.
4. Se houve `Message`, `app::update(model, message)` produz o proximo `Model` e,
   opcionalmente, um `Effect` descrevendo o I/O necessario.
5. `bin::main` executa o `Effect` (unico ponto que toca o disco). Falha de I/O
   encerra a aplicacao: o erro sobe, o terminal e restaurado e so entao a mensagem
   e impressa.
6. Volta ao passo 1 ate `running_state == Done`.

Antes do passo 1, no boot: `bin::main` le a configuracao, resolve qual dicionario
abrir e o carrega. Tudo isso acontece **antes** de `ratatui::init()`, para que TOML
ou JSON invalido aborte sem nunca entrar na tela alternativa do terminal.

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
  o `&Model`. Ex.: `main_menu`, `add_menu`, `add_entry`, e futuramente `add_variation`.
- **`ui/view.rs`** - despacha para a tela certa conforme `model.flow`.

**TEA e selecao:** widgets de selecao (menu, seletor de sugestao) sao desenhados a
partir de um indice que vive no `Model`, nao em estado interno do widget. Isso mantem
o `view` puro e a selecao testavel pelo `update`.

---

## 6. Efeitos e persistencia

`update` e puro: nao le nem escreve arquivo. Toda escrita em disco e descrita como
dado e executada fora dele.

```rust
pub fn update(model: Model, message: Message) -> (Model, Option<Effect>)
```

- **`Effect`** e um enum na camada `app` que descreve o I/O desejado. Hoje tem uma
  variante, `SaveDictionary`, sem payload: quem executa le `model.dictionary`, que
  ja conhece o proprio caminho. Carregar o dicionario dentro do `Effect` clonaria
  milhares de entradas a cada insercao confirmada.
- **`bin::main`** e o unico executor: recebe o `Effect` e chama `domain::dictionary`.
- **Falha de I/O e fatal.** O erro sobe pelo `run`, o `main` restaura o terminal e so
  entao propaga. Como salvamos apos cada insercao confirmada, o disco ja esta em dia
  ate a entrada anterior: a perda se limita a entrada corrente, e nao existe estado
  sujo nem divergencia entre memoria e disco para o usuario raciocinar.
- **Testes do `update`** continuam puros: assertam o `Effect` devolvido, sem tocar
  o sistema de arquivos.

`Option<Effect>` e nao `Vec<Effect>`: nenhuma mensagem precisa de dois efeitos hoje.
Vira `Vec` quando precisar.

Isso mantem a regra de ouro: `update` nunca toca no terminal nem no disco.

**Escrita transacional (RNF-03):** `Dictionary::save_to` grava num arquivo temporario
no mesmo diretorio e so entao faz `rename` sobre o destino. O JSON permanece integro
mesmo se o processo morrer no meio da escrita, e nenhum artefato temporario sobra.

**Formato (RF-05):** o dicionario preserva a ordem original das entradas (serde_json
com `preserve_order`) e serializa no formato Plover, uma entrada por linha e chaves
sem indentacao, para manter o diff limpo em dicionarios versionados.

**Dicionario ativo:** resolvido por `config::resolve_dictionary_path`, com precedencia
argumento de CLI sobre a chave `dictionary` do TOML. Valor vazio nos dois niveis
equivale a ausente e aborta antes de abrir a TUI, com uma mensagem que ensina as duas
saidas. O arquivo de config vive em `<dir de config do SO>/stenust/config.toml` e e
o futuro lar da tabela de flexoes da RF-06. Config ausente nao e erro; TOML invalido e.

Apontar para um arquivo inexistente e legitimo e significa comecar um dicionario novo.
O custo aceito e que um path digitado errado tambem abre um dicionario vazio, com cara
de normal. Por isso o rodape exibe o dicionario ativo e a contagem de entradas: e o
unico sinal que denuncia o engano.

---

## 7. Convencoes de UI

- **Sem borda externa:** layout limpo sobre fundo preto, fiel ao design refinado.
- **Versao dinamica:** o rodape le a versao de `env!("CARGO_PKG_VERSION")`.
- **Arte do titulo:** lida de `stenust.txt` (arte ascii em blocos), renderizada na
  cor de destaque do tema.

---

## 8. Estrategia de testes

| Alvo | Como |
|------|------|
| `update` (TEA) | Testes de transicao: dado `Model` + `Message`, asserta o proximo `Model` e o `Effect` devolvido. Puros, rapidos, sem terminal nem disco. |
| `input` | Mapeia tecla -> `Message` esperada por estado. |
| persistencia | `save_to` / `load` contra diretorio temporario: round-trip, formato Plover e ausencia de artefato temporario. |
| `domain` | Testes unitarios das regras (conflito, conjugacao, esteno reduzido, busca). |
| widgets `ui` | Render contra `ratatui::backend::TestBackend`, assertando o `Buffer` resultante (simbolo de selecao, cor do item ativo, etc.). |

Cobertura por testes e obrigatoria para os modulos criticos (RNF / secao 4.3 dos
requisitos).

---

## 9. Dependencias principais

| Biblioteca | Finalidade |
|------------|------------|
| `ratatui` (0.30) | Render da TUI |
| `crossterm` (0.29) | Backend de terminal e eventos |
| `serde` / `serde_json` | I/O do dicionario JSON (Plover), preservando ordem |
| `color-eyre` | Relatorio de erros em desenvolvimento |
| `tempfile` (3) | Escrita atomica do dicionario: grava num arquivo temporario no mesmo diretorio antes do `rename` |
| `toml` (0.8) | Parse do `config.toml` de configuracao |
| `dirs` (5) | Resolve o diretorio de configuracao do SO e expande `~` no caminho do dicionario |
