# Spec: Busca e navegacao no dicionario

**Data:** 2026-07-20
**Branch de trabalho:** `feat/dictionary-search` (merge em `develop`)
**Arquitetura de referencia:** `docs/architecture.md`
**Requisitos:** RF-03.1 (busca por esteno), RF-03.2 (busca por palavra)

---

## 1. Objetivo

Hoje o item "buscar" do menu principal leva a um beco sem saida. `MenuActivate`
coloca o app em `AppFlow::Searching`, mas nenhuma tela cobre esse estado (`view.rs`
cai no `placeholder`) e nenhum mapeamento de teclas cobre esse estado
(`input.rs` cai no `map_menu_key`, onde `q` e `Esc` viram `Quit`). O usuario que
entra na busca so sai fechando o programa.

Esta fatia implementa a busca de verdade: um campo de texto que filtra em tempo
real, com a lista de resultados logo abaixo, e `Esc` voltando ao menu.

O objetivo de produto e o usuario entender o dicionario que ele tem no momento.
Por isso a tela e tambem um navegador: query vazia lista o dicionario inteiro.

Ela tambem da consumidor a codigo que hoje existe sem uso: `Dictionary::line_of`
(implementado para RF-02.3, zero call sites fora do `conflict.rs`) e remove estado
orfao que ninguem produz nem consome (`Model.search_query`,
`Message::UpdateSearchQuery`).

## 2. Escopo

Dentro:
- `domain/search.rs`: implementa os dois `todo!()` e adiciona a busca unificada.
- Casamento com dobra de acento inteligente (secao 3).
- `AppFlow::Searching` passa a carregar `SearchState`.
- `map_search_key`: mapeamento de teclas proprio da tela.
- `screens/search.rs` e `widgets/result_list.rs`: novos.
- `quote` promovida de privada em `dictionary.rs` para publica em `entry.rs`.
- Correcao do fixture inconsistente em `tests/search.rs` (secao 7).
- Testes: `search`, `tea_transitions`, `input_mapping`, `ui_widgets`.

Fora (fatias futuras):
- Forma reduzida do esteno na lista. E a RF-04.1, stub separado
  (`domain/steno.rs::reduced`), com suite RED propria.
- Acoes sobre um resultado (editar, deletar, saltar para resolucao de conflito).
  A tela nasce somente de leitura, e por isso nao tem cursor de selecao.
- Destaque visual do trecho casado dentro da linha.
- Scrollbar visual.
- Busca com modo (alternar entre "so esteno" e "so palavra"). O input e unico e
  casa nos dois campos.

## 3. Regra de casamento

### 3.1 Sintaxe JSON e invisivel

O requisito e que a busca nao case com a sintaxe do arquivo: as aspas que delimitam
chave e valor, os dois-pontos separadores, as virgulas de fim de linha e as chaves
do objeto. Casar com elas traria as 2038 entradas de uma vez e nao informaria nada.

Isso nao exige sanitizacao nenhuma. `Dictionary` guarda `Entry { steno, translation }`
**pos-parse**: quando o `serde_json` termina, a sintaxe ja foi consumida e nao existe
mais nesses campos. Casar contra `entry.steno` e `entry.translation` ignora a sintaxe
por construcao, e a sintaxe so reaparece na renderizacao.

A consequencia desejada e que aspas e dois-pontos permanecem buscaveis como
conteudo:

| query | casa | por que |
|---|---|---|
| `{^` | `"EUWPHS": "{^i^}"` | os operadores Plover fazem parte do valor |
| `:` | `"...": "{PLOVER:TOGGLE}"` e afins | so onde o `:` esta no miolo |
| `"` | so entradas com aspa escapada no valor | aspas estruturais nunca entram no `Entry` |

Os 93 operadores Plover do dicionario de referencia (`{^H}`, `{^ar}`, `{#Return}`,
`{PLOVER:TOGGLE}`) sao conteudo comum, nao casos especiais: aparecem na lista e sao
buscaveis como qualquer outra entrada.

### 3.2 Dobra de acento inteligente

Query sem acento casa amplo (acentuado e nao acentuado). Query com acento exige
acento exato. E o mesmo padrao do smart-case do ripgrep, aplicado a diacriticos.
Digitar plano acha rapido; digitar o acento refina.

```
query "distancia"  ->  SKTA*EUBP "distancia"  +  SKTAEUBPS "distância"
query "distância"  ->  somente SKTAEUBPS "distância"
```

Uma tabela serve os dois lados:

```rust
fn fold_char(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'ê' | 'è'       => 'e',
        'í' | 'ì' | 'î'       => 'i',
        'ó' | 'ô' | 'õ' | 'ò' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç'                   => 'c',
        other                 => other,
    }
}

fn has_diacritics(text: &str) -> bool {
    text.to_lowercase().chars().any(|c| fold_char(c) != c)
}

fn normalize(text: &str, fold: bool) -> String {
    let lowered = text.to_lowercase();
    if fold { lowered.chars().map(fold_char).collect() } else { lowered }
}

pub fn matches(haystack: &str, query: &str) -> bool {
    let fold = !has_diacritics(query);
    normalize(haystack, fold).contains(&normalize(query, fold))
}
```

`has_diacritics` e definido como "existe caractere que a dobra alteraria", entao a
mesma tabela decide o modo e executa a dobra. O conjunto de diacriticos do portugues
e fechado e pequeno, o que dispensa `unicode-normalization` como dependencia.

Casamento e sempre insensivel a caixa, nos dois campos. Esteno e maiusculo por
convencao, mas exigir caixa do usuario nao traz ganho.

### 3.3 API do modulo

| fn | assinatura | observacao |
|---|---|---|
| `matches` | `(&str, &str) -> bool` | primitiva, testada direto |
| `search_by_steno` | `(&Dictionary, &str) -> Vec<&Entry>` | assinatura ja fixada pela suite RED |
| `search_by_translation` | `(&Dictionary, &str) -> Vec<&Entry>` | idem |
| `search` | `(&Dictionary, &str) -> Vec<usize>` | uniao dos dois campos, indices, e o que a UI consome |

As tres funcoes de busca sao casca fina sobre `matches`: nenhuma tem regra propria de
comparacao. Caixa e acento se comportam igual em busca por esteno, por traducao e na
unificada.

Query vazia devolve tudo sem caso especial: `contains("")` e sempre verdadeiro.

`search` devolve indices e nao `Vec<Entry>` por dois motivos. Evita clonar as
entradas a cada tecla digitada, e o indice e a propria fonte do numero de linha
(`indice + 2`, mesma regra do `line_of`), que a exibicao precisa.

## 4. Estado e fluxo TEA

### 4.1 Onde vivem os resultados

Resultados filtrados sao estado derivado cacheado no `Model`, recomputado no
`update`. Nao sao derivados na `view`.

O motivo e o limite de rolagem: para impedir que o offset passe do fim da lista, o
`update` precisa saber quantos resultados existem. Sem isso, `Up` fica inerte por
N teclas ate o offset voltar ao intervalo valido, e a rolagem fica esponjosa.

Isso tambem segue o padrao ja estabelecido no repo. `model.conflicts` e exatamente
esta forma (estado derivado, cacheado, recomputado por `recompute_conflicts`), e o
commit `refactor(app): make model.conflicts the single source of truth` firmou a
convencao. Derivar busca de outro jeito criaria duas convencoes para a mesma coisa.

### 4.2 Estado

```rust
pub struct SearchState {
    pub query: TextInput,
    pub results: Vec<usize>,
    pub scroll: usize,
}
```

`AppFlow::Searching` deixa de ser variante unitaria e passa a carregar
`SearchState`, seguindo `AddingEntry(AddEntryState)`.

Reusar `TextInput` (o do `app/`, nao o widget) traz cursor, `Home`/`End` e edicao no
meio do texto sem codigo novo.

Isso remove dois orfaos: `Model.search_query: String` e
`Message::UpdateSearchQuery(String)`. Nenhum dos dois tem produtor ou consumidor
hoje; ambos sao substituidos por `SearchState.query`.

### 4.3 Mensagens

Novas: `ScrollUp`, `ScrollDown`, `ScrollPageUp`, `ScrollPageDown`.

A edicao do texto reusa `Message::EditInput(EditOp)`, que ja existe e ja e roteada
por `model.flow`.

### 4.4 Transicoes

| gatilho | efeito |
|---|---|
| entrada em `Searching` (`MenuActivate` na opcao 1, ou `StartSearch`) | monta `SearchState` e roda `recompute_search`, deixando `results` com todos os indices |
| `EditInput(op)` em `Searching` | aplica em `state.query`, recomputa `results`, zera `scroll` so se o texto da query mudou |
| `ScrollUp` / `ScrollDown` | `scroll` mais ou menos 1, limitado |
| `ScrollPageUp` / `ScrollPageDown` | `scroll` mais ou menos `PAGE_STEP`, limitado |
| `Cancel` | ja cai no ramo `_ => Browsing` existente, sem mudanca |

Popular `results` na entrada e obrigatorio: `SearchState::default()` nasce com
`results` vazio, o que renderizaria uma lista vazia num dicionario cheio.

Zerar `scroll` a cada tecla evita o estado de "filtrei e a lista sumiu", em que a
query nova tem menos resultados que o offset atual.

Limite: `scroll` fica em `0..=results.len().saturating_sub(1)`. Limitar pelo total, e
nao por `total - altura_do_viewport`, e deliberado: a altura e assunto da `view`, e
deixar a ultima entrada chegar ao topo e comportamento comum de paginador.

`PAGE_STEP` e constante (`10`) pelo mesmo motivo. Vazar geometria de tela para o
`Model` exigiria tratar evento de resize e guardar altura no estado, o que e caro
demais para o ganho. Se incomodar na pratica, essa e a alternativa.

## 5. Teclas

`map_key` ganha o ramo `AppFlow::Searching(_) => map_search_key(key)`.

```
Esc                                   -> Cancel
Up / Down                             -> ScrollUp / ScrollDown
PageUp / PageDown                     -> ScrollPageUp / ScrollPageDown
Backspace Delete Left Right Home End  -> EditInput
Char(c)                               -> EditInput(Insert(c))
```

Nao existe atalho de `q` para sair. Todo caractere pertence ao input, entao `Esc` e
a unica saida da tela. E o comportamento correto, e o oposto do atual: hoje `q` e
`Esc` encerram o programa a partir da busca.

Setas laterais pertencem ao cursor do texto, nunca a lista. Por isso a lista rola
com `Up`/`Down` e nao ha cursor de selecao competindo por essas teclas.

## 6. Interface

### 6.1 Tela

```
_top_pad     Length(1)
input        Length(3)     TextInput, InputVisual::Focused
count        Length(1)     "N resultados"
_gap         Length(1)
list         Min(0)        ResultList
hint         Length(1)     "Voltar: <Esc>   Rolar: <setas>"
```

Sem `TitleBanner` e sem `Footer`. E uma tela de leitura, e o banner consome 7 linhas
mais o espacamento: em terminal de 30 linhas, isso e a diferenca entre 15 e 23
resultados visiveis. A linha `count` ja cobre a informacao de contagem que o rodape
daria. O hint segue a construcao do `add_entry`
(`Line::styled(..., theme.link)`).

Indentacao horizontal de 6 colunas, igual ao `main_menu`.

Cursor posicionado por `cursor_position(input_area, &state.query)`, helper existente.

### 6.2 `widgets/result_list.rs`

```rust
pub struct ResultList<'a> {
    dictionary: &'a Dictionary,
    results: &'a [usize],
    scroll: usize,
    theme: &'a Theme,
}
```

Sem estado, no molde do `Menu`: fatia `results[scroll .. min(scroll + altura, len)]`,
monta `Vec<Line>`, renderiza num `Paragraph`.

Nao usamos `List` com `ListState`. Ela daria rolagem sem selecao via
`offset_mut()`, mas exige `render_stateful_widget` com `&mut ListState`, e a
assinatura `view(model: &Model, frame)` e imutavel por design. Seria preciso ou
passar `&mut Model` para a view, ou construir um `ListState` descartavel por frame.
O `Menu` ja resolveu esse mesmo problema sem widget stateful.

Formato de linha, no estilo do `bat`:

```
 1983 | "EUBPT": "interesso"
 ^^^^   ^^^^^^^  ^^^^^^^^^^^
 dim    selected    normal
      ^        ^^
      dim      dim
```

Numero da linha e `indice + 2`, mesma regra do `line_of`. Sem virgula no fim: a lista
e visualizacao, nao trecho de arquivo colavel, e a virgula so polui.

Chave e valor passam por `quote` para exibir exatamente como estao no arquivo,
inclusive escapes. `quote` hoje e privada em `dictionary.rs`; move para
`domain/entry.rs` como publica, com `Dictionary::to_json` continuando a usa-la. Uma
regra de escape, um lugar so.

Lista vazia renderiza "nenhum resultado" em vez de area em branco.

### 6.3 `view.rs`

Ganha `AppFlow::Searching(_) => search::render(model, &theme, frame)`. O
`placeholder` permanece somente para `ResolvingConflict`.

## 7. Correcao dos testes RED existentes

Dois testes de `tests/search.rs` nao podem passar juntos. O fixture e:

```rust
("KAT", "gato"), ("KATS", "gatos"), ("KAU", "cao"), ("KOR", "correr")
```

`finds_entries_whose_translation_contains_the_query` busca `"gat"` e espera
`["gato", "gatos"]`, o que fixa semantica de substring.
`translation_search_is_case_insensitive` busca `"GATO"` e espera 1 resultado. Mas
`"gatos".contains("gato")` e verdadeiro, entao sob substring a resposta e 2. O
segundo teste escolheu sem querer uma query com colisao de prefixo dentro do proprio
fixture.

Correcao: a query passa de `"GATO"` para `"CORRER"`, que e unica no fixture. Preserva
a intencao do teste (verificar insensibilidade a caixa) sem depender de containment.

## 8. Estrategia de testes (TDD)

Ordem vermelho -> verde por suite.

| Suite | Testes |
|---|---|
| `search` | 4 existentes saem do `#[ignore]`, com o fixture da secao 7 corrigido. Novos: query plana casa acentuada e plana, query acentuada casa somente acentuada, uniao casa esteno ou traducao, query vazia devolve todos os indices, `{^` casa `{^i^}`, `:` traz somente entradas com `:` no miolo, `"` idem |
| `tea_transitions` | entrar em `Searching` popula `results` com o dicionario inteiro, digitar filtra e zera `scroll`, `scroll` respeita o limite nas duas pontas, `Esc` volta para `Browsing` sem encerrar o app |
| `input_mapping` | `Esc` em `Searching` mapeia `Cancel` e nao `Quit`, `Char('q')` mapeia `EditInput(Insert('q'))` e nao `Quit`, `Left`/`Right` mapeiam `EditInput` e nao rolagem |
| `ui_widgets` | `ResultList` renderiza o formato `bat` sem virgula final, `scroll` pula as primeiras N linhas, lista vazia mostra "nenhum resultado" |

Os testes de `search` sobre sintaxe JSON (`:` e `"`) sao os que travam o requisito
central da secao 3.1, e os de `input_mapping` sao os que travam a correcao do beco
sem saida. Nenhum dos dois deve ser removido em refatoracoes futuras.

## 9. Dependencias novas

Nenhuma.

## 10. Impacto no codigo existente

| Arquivo | Mudanca |
|---|---|
| `src/domain/search.rs` | Implementa os dois `todo!()`, adiciona `matches` e `search` |
| `src/domain/entry.rs` | Recebe `quote` como funcao publica |
| `src/domain/dictionary.rs` | `to_json` passa a usar `entry::quote`; `quote` local sai |
| `src/app/model.rs` | `SearchState` novo, `Searching` passa a carregar payload, `Model.search_query` sai |
| `src/app/message.rs` | Quatro mensagens de rolagem entram, `UpdateSearchQuery` sai |
| `src/app/update.rs` | Ramo de `Searching`, `recompute_search`, `PAGE_STEP` |
| `src/app/input.rs` | `map_search_key` e ramo novo no `map_key` |
| `src/ui/screens/search.rs` | Novo |
| `src/ui/screens/mod.rs` | Exporta `search` |
| `src/ui/widgets/result_list.rs` | Novo |
| `src/ui/widgets/mod.rs` | Exporta `result_list` |
| `src/ui/view.rs` | Ramo de `Searching` |
