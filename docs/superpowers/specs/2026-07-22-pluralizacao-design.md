# Spec: Pluralizacao e o primeiro passo da esteira

**Data:** 2026-07-22
**Branch de trabalho:** `feat/pluralization` (merge em `develop`)
**Arquitetura de referencia:** `docs/architecture.md`
**Spec anterior:** `docs/superpowers/specs/2026-07-21-fluxo-transacional-design.md` (fatia 1; a secao 7 dela registra as decisoes que esta spec executa)
**Requisitos:** RF-01.4 (sugestao automatica de pluralizacao), RF-01.7 (usuario altera a sugestao), RF-01.8 (pular etapas), RF-01.6 (varredura de conflito incluindo flexoes derivadas)

---

## 1. Objetivo

`domain/pluralize.rs` tem dois `todo!()` e `tests/pluralization.rs` tem quatro
testes `#[ignore]`. Nada no app sugere plural.

Esta fatia implementa a sugestao e a liga ao fluxo de adicao: depois de confirmar a
entrada base de um substantivo, o usuario recebe uma tela com candidatas de esteno
e de palavra, aceita uma, edita a seu gosto, ou pula. O que ele aceitar entra no
lote transacional que a fatia 1 construiu, e e gravado junto com a base quando ele
escolher Salvar.

E a **fatia 2 de 2** do par transacional. Ela tambem e o primeiro passo real da
esteira que a conjugacao (RF-06) vai estender.

## 2. Escopo

Dentro:
- `pluralize_word` e `pluralize_steno`, devolvendo `Vec<String>`.
- `detect_conflict_in`, que checa contra `dicionario` uniao `pending`.
- `AppFlow::SuggestingPlural(PluralState)`.
- `widgets/suggestion_column.rs` e `screens/plural_step.rs`, novos.
- `map_plural_key`, primeiro mapeamento a olhar `key.modifiers`.
- Remocao de `AddEntryState.flexao_index`, que fica orfao.
- Reescrita dos quatro testes RED de `pluralization` e do teste de `flexao_index`.
- Testes: `pluralization`, `conflict_detection`, `tea_transitions`, `input_mapping`, `ui_widgets`.

Fora:
- Conjugacao verbal (RF-06). Esta fatia deixa uma segunda etapa possivel, nao a constroi.
- Esteira generica com N passos. Sao dois passos; generalizar a partir de um caso
  e como se erra. A conjugacao tera sua propria forma, ainda desconhecida.
- Tecla de ajuda `?`. Aparece no rodape dos prototipos, mas nao tem desenho.
- Rolagem da lista na tela de revisao. Com lote de duas entradas nao aperta; volta
  quando a conjugacao crescer o lote.
- Correcao geral do tratamento de modificadores nas outras telas (hoje `Ctrl+C`
  insere um `c` literal). Esta fatia usa modificador so onde o desenho pede.

## 3. Dominio

### 3.1 Regra do esteno

Determinstica, tres casos, derivada de 30 pares singular/plural extraidos de
`docs/example_dict.json`:

| Termina em | Plural | Evidencia |
|---|---|---|
| `D` ou `S` | `+Z` | `TOD`->`TODZ`, `SKEUD`->`SKEUDZ`, `KREUS`->`KREUSZ`, `TPEUWS`->`TPEUWSZ` |
| `Z` | `S` **antes** do `Z` | `AZ`->`ASZ`, `A*Z`->`A*SZ`, `KOEUZ`->`KOEUSZ` |
| resto | `+S` | `TFEUH`->`TFEUHS`, `PAW`->`PAWS`, `SEUT`->`SEUTS` |

O caso do `Z` **nao esta em `anotacoes.md`**. Foi descoberto nos dados, com tres
confirmacoes independentes, e faz sentido fonetico: aquele `Z` final e o marcador
de "S com som de Z" da secao 12.2, logo faz parte do radical e o `S` de plural
entra antes dele.

Quatro dos trinta pares (`ABPT`->`AT`, `L`->`L-S`, `E`->`LRET`,
`SAOEUTS`->`SEUHTS`) sao brevegramas arbitrarios e nao derivam de regra nenhuma.
Isso confirma que a funcao e sugestao, nunca autoridade, e e por isso que o
usuario sempre pode digitar por cima.

Devolve sempre uma candidata. Continua `Vec<String>` para a coluna da UI ficar
uniforme com a da palavra, e para a conjugacao poder devolver varias sem trocar a
assinatura.

### 3.2 Regra da palavra

Primeira que casar vence:

| Terminacao | Sugestoes | Nota |
|---|---|---|
| `-cao`, `-sao`, `-ssao`, `-zao` | `-oes` | confiavel, e o grupo `-H` da secao 14 |
| `-ao` (outras) | `-oes`, `-aos`, `-aes` | ambiguo, tres candidatas, mais comum primeiro |
| `-m` | `-ns` | homem -> homens |
| `-al` `-el` `-ol` `-ul` | `-ais` `-eis` `-ois` `-uis` | acento entra em `el` e `ol` |
| `-r` `-z` | `+es` | mar -> mares, luz -> luzes |
| `-s` | a propria palavra, e `+es` | duas candidatas, cobre a tonica sem detecta-la |
| `-x` | invariavel | torax |
| vogal | `+s` | hora -> horas |

`-n` fica de fora da tabela de proposito: no portugues moderno, palavras terminadas
em `-n` vao para `-ns`, nao `-es` (`hifen`->`hifens`, `polen`->`polens`), e o que o
`+s` do caso padrao ja produz. Uma regra dedicada so pioraria a saida. O acento
grafico ainda cai na forma real do plural, mas detectar isso exige saber a silaba
tonica, o que este desenho deliberadamente nao tenta fazer.

O `-ao` e ambiguo de verdade e a escolha e lexical, nao derivavel: `visao`->`visoes`,
`mao`->`maos`, `pao`->`paes`. O dicionario de referencia contem `cidadao`, cujo
plural e `cidadaos`, entao a regra ingenua erraria. Por isso tres candidatas.

`-il` fica de fora de proposito: `funil`->`funis` e `fossil`->`fosseis` divergem
pela silaba tonica, que nao se deriva da grafia sem dicionario. Cai no `+s` e o
usuario corrige.

A terminacao e reconhecida sobre a forma minuscula da palavra, mas a sugestao e
construida cortando a terminacao da string **original** e concatenando o sufixo em
minusculas. Assim o radical mantem a caixa que tinha: `Visao` produz `Visoes`, nao
`visoes` nem `VisOES`. Comparar em minusculas e cortar no original evita ter que
lidar com caixa em cada uma das oito regras.

### 3.3 Conflito contra o lote

```rust
pub fn detect_conflict_in(
    dictionary: &Dictionary,
    pending: &[Entry],
    steno: &str,
    translation: &str,
) -> Option<Conflict>
```

`detect_conflict` compara so contra o dicionario. Com o lote, a entrada base ja
esta em `pending` mas ainda nao no disco, entao o plural precisa ser checado
contra os dois, senao base e plural colidem e passam batido. Esta era a
pre-condicao registrada na secao 7 da spec anterior.

Precedencia: o dicionario primeiro, o lote depois. Uma colisao com o dicionario e
mais informativa, porque tem numero de linha.

Colisao **dentro** do lote nao tem numero de linha, porque a entrada ainda nao
esta no arquivo. `Conflict.line` fica `0` nesses casos, que e o que
`detect_conflict` ja faz quando `line_of` nao acha.

`detect_conflict` continua existindo e continua sendo usada pela entrada base;
`detect_conflict_in` e a versao que enxerga o lote.

## 4. Estado e fluxo

### 4.1 Estado

```rust
pub struct PluralState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub steno_candidates: Vec<String>,
    pub word_candidates: Vec<String>,
    pub steno_index: usize,
    pub word_index: usize,
    pub focused: AddField,
    pub category: Option<WordCategory>,
}
```

`AppFlow` ganha `SuggestingPlural(PluralState)`.

`focused` reusa o `AddField` existente. E o mesmo foco que o `<Tab>` alterna entre
os dois campos, e e ele que decide qual coluna o `Ctrl+Up`/`Ctrl+Down` move. Os
prototipos mostravam isso como `[1]` ou `[2]` em verde acima da coluna, mas esse
rotulo foi removido (secao 5): quem indica o foco na tela e a borda do campo de
texto. Um conceito de foco, uma manifestacao visual.

`category` e carregada pelo mesmo motivo que `ReviewingBatch` a carrega: a
transicao destroi o `AddEntryState`, e voltar precisa reconstrui-lo fielmente.

**`AddEntryState.flexao_index` e removido.** `SuggestingPlural` assume o papel que
o campo reservava, e deixar estado sem consumidor ja foi problema duas vezes neste
projeto (`Model.search_query`, `Message::UpdateSearchQuery`).

### 4.2 Duas variantes, nao uma esteira generica

Sao dois passos: a entrada base e o plural. Cada um tem tela propria, teclas
proprias e estado proprio, entao cada um e uma variante de `AppFlow`, do jeito que
`AddMenu`, `AddingEntry`, `ReviewingBatch` e `Searching` ja sao.

Construir uma esteira generica de N passos agora significaria generalizar a partir
de um unico caso, sem conhecer a forma da conjugacao, que e o outro consumidor.
A conjugacao vira com varios slots nomeados vindos de config (RF-01.5), o que e
uma forma diferente. Generalizar quando o segundo caso existir.

### 4.3 Fluxo

```
entrada base (add_entry)
  | Enter: valida, empilha a base
  |
  +- verbo -----------> ReviewingBatch          (como na fatia 1)
  |
  +- nao-verbo -> SuggestingPlural
                    Tab                alterna a coluna focada
                    Ctrl+Up/Down       move a selecao, preenche o campo
                    Enter              valida, empilha, -> ReviewingBatch
                    Ctrl+Right         pula, NAO empilha, -> ReviewingBatch
                    Ctrl+Left          desempilha a base, -> AddingEntry
                    Esc                aborta, limpa o lote
```

O invariante do lote: **voltar um passo desempilha a entrada que aquele passo
produziu.** Logo `pending.len()` e sempre o numero de passos concluidos.

| gatilho | efeito em `pending` |
|---|---|
| `ConfirmEntry` na base | empilha a base |
| `Enter` no plural | empilha o plural |
| `Ctrl+Left` no plural | desempilha a base |
| `Ctrl+Right` no plural | nada |
| Voltar a Editar na revisao | desempilha a ultima, reabre o passo dela |
| Cancelar ou `Esc` | limpa tudo |

`Ctrl+Left` reconstroi o `AddEntryState` a partir da entrada que desempilhou: o
`steno` e a `translation` vem dela, a `category` vem do `PluralState`, e o
`focused` volta ao padrao. Confirmar de novo dali repete o caminho normal, ou
seja, empilha a base e reabre o passo de plural com as candidatas recalculadas
sobre o valor novo. Se `pending` estiver vazio, o que a maquina de estados nao
alcanca, o editor abre vazio com a `category` preservada, em vez de entrar em
panico.

**Voltar a Editar reabre o passo, nao um editor solto.** Com lote de duas entradas
ele reabre o passo de plural, e dali `Ctrl+Left` caminha ate a base. Isso tambem
evita um erro: se reabrisse o plural num editor comum, confirmar geraria o plural
do plural (`horas` -> `horass`).

As candidatas sao calculadas uma vez, na entrada do passo, a partir da entrada
base. Os campos nascem preenchidos com `candidates[0]` de cada coluna. Mover a
selecao sobrescreve o campo correspondente; digitar por cima e livre. Num dos
prototipos o campo esteno contem `-R/EUR` enquanto as sugestoes sao `-R/AR`,
`-R/ER` e `-R/*EUR`, exatamente esse caso.

Conflito no passo de plural e reativo, igual a base: recomputado a cada
`EditInput` via `detect_conflict_in`, e o `Enter` bloqueia enquanto houver.

## 5. Tela

```
_top_pad   Length(1)
title      Length(TitleBanner::HEIGHT)
_gap       Length(1)
label      Length(1)    "Sugestoes (pluralizacao):"
_gap       Length(1)
columns    Min(0)       duas colunas, split 50/50
warn       Length(1)    aviso de conflito, igual add_entry
fields     Length(3)    os dois TextInput, split 50/50
hint       Length(1)
```

Com `TitleBanner`, ao contrario da tela de revisao. O motivo e diferente: esta e
tela de edicao, irma do `add_entry`, que tem banner, e sua altura e fixa. A de
revisao e lista que cresce.

O split 50/50 e o mesmo `Layout::horizontal([Percentage(50), Percentage(50)])` que
o `add_entry` ja usa nos campos, entao colunas e campos ficam alinhados
verticalmente.

Widget novo, usado duas vezes:

```rust
pub struct SuggestionColumn<'a> {
    candidates: &'a [String],
    selected: Option<usize>,
    focused: bool,
    theme: &'a Theme,
}
```

Sem cabecalho. Os prototipos mostravam `[1]`/`[2]` acima de cada coluna, mas o
rotulo so existia para reservar um atalho de tecla numerica que trocaria o foco
entre as colunas; esse atalho nunca foi construido e ficou desnecessario, porque
`Tab` e `Ctrl+Up`/`Ctrl+Down` ja cobrem a navegacao e a linha de hint ja ensina as
duas. O rotulo foi removido em vez de implementar o atalho.

A indicacao de foco, que o cabecalho carregava alternando entre `theme.selected` e
`theme.normal`, passa a viver so na borda do campo de texto logo abaixo, via
`InputVisual::Focused`. Como as colunas ficam sobre seus campos no split 50/50, a
associacao e espacial. `focused` continua existindo e continua controlando se o
cursor de selecao aparece, sem mais afetar cabecalho nenhum.

`selected` e `Option` porque o campo de texto e livre: o usuario digita por cima
da sugestao, e a partir dai o texto nao corresponde a candidata nenhuma. A tela
calcula o valor procurando o conteudo do campo entre as candidatas, entao o cursor
aparece so quando o campo de fato contem uma delas. Marcar uma posicao fixa faria
o cursor apontar para candidata diferente da que esta no campo, e a navegacao
seguinte pareceria nao fazer nada.

Hint sem o `Ajuda: "?"` que os prototipos mostram: ajuda nao tem desenho, e
prometer tecla que nao faz nada e pior que nao prometer.

Cursor do terminal posicionado no campo focado, via `cursor_position`, como no
`add_entry`.

## 6. Teclas

`map_plural_key`, novo braco em `map_key`:

```
Tab                                   -> ToggleField
Ctrl+Up                               -> PreviousSuggestion
Ctrl+Down                             -> NextSuggestion
Ctrl+Left                             -> PreviousFlexao
Ctrl+Right                            -> SkipFlexao
Enter                                 -> AdvanceFlexao
Esc                                   -> Cancel
Backspace Delete Left Right Home End  -> EditInput
Char(c)                               -> EditInput(Insert(c))
```

Mensagens novas: `PreviousSuggestion`, `NextSuggestion`, `PreviousFlexao`.
`AdvanceFlexao` e `SkipFlexao` ja existem e finalmente ganham consumidor, com a
semantica que a spec anterior fixou: aceitar-e-avancar contra pular.

**Por que nao `+` e `-`, que e o que os prototipos mostram.** `-` e caractere de
esteno, e dos mais frequentes: `TP-GH`, `SK-T`, `-D`, `L-S`, `K-Z`, `SP-R`,
`SR-R`, e os proprios `-R/AR` e `-HS` que aparecem nos prototipos. Se `-` navegasse
sugestao, seria impossivel digitar hifen no campo onde ele mais aparece.

`Ctrl` mais setas fecha um sistema: horizontal anda na esteira, vertical anda nas
sugestoes, setas nuas ficam com o cursor do texto, e todo caractere continua
digitavel.

Esta e a primeira tela a olhar `key.modifiers`. As outras ignoram, que e o motivo
de `Ctrl+C` inserir um `c` literal hoje. Corrigir isso em geral esta fora do
escopo.

## 7. Estrategia de testes (TDD)

Ordem vermelho -> verde por suite.

| Suite | Testes |
|---|---|
| `pluralization` | os 4 existentes saem do `#[ignore]` e sao reescritos para `Vec<String>`. Novos: `-cao`/`-sao`/`-zao` dao so `-oes`; `-ao` ambiguo da as tres na ordem; `-al`/`-el`/`-ol`/`-ul`; `-m`; `-r` e `-z`; `-s` da invariavel e `+es`; `-x` invariavel; esteno em `D` ou `S` da `+Z`; esteno em `Z` insere antes; esteno comum da `+S` |
| `conflict_detection` | `detect_conflict_in` acha colisao contra o dicionario; acha contra o `pending`; colisao no lote devolve `line: 0`; sem colisao devolve `None` |
| `tea_transitions` | substantivo vai para o passo de plural e verbo vai direto para a revisao; `Enter` empilha e vai para a revisao; `SkipFlexao` vai para a revisao sem empilhar; `PreviousFlexao` desempilha a base e volta ao editor; `NextSuggestion`/`PreviousSuggestion` circulam na coluna focada e preenchem o campo; conflito bloqueia o `Enter`; Voltar a Editar reabre o passo de plural |
| `input_mapping` | as quatro combinacoes de `Ctrl` mais seta mapeiam suas mensagens; `-` e `+` nus mapeiam `EditInput`, nao navegacao; `Tab` mapeia `ToggleField`; `Enter` mapeia `AdvanceFlexao` |
| `ui_widgets` | coluna focada marca cabecalho e cursor, nao focada nao marca; a tela mostra as duas colunas e os dois campos; o aviso de conflito aparece quando ha conflito |

O teste de `-` nu mapeando `EditInput` trava a decisao da secao 6; sem ele alguem
"corrige" para o prototipo depois e quebra a digitacao de esteno.

**Testes existentes que viram caracterizacao do comportamento novo**, reescritos e
nao deletados: os quatro de `pluralization` (assinatura muda de `String` para
`Vec<String>`) e `skip_flexao_advances_the_pipeline_without_inserting`, que hoje
afirma `flexao_index == 1` no `AddEntryState` e passa a afirmar que `SkipFlexao`
avanca o passo de plural sem empilhar.

## 8. Dependencias novas

Nenhuma.

## 9. Impacto no codigo existente

| Arquivo | Mudanca |
|---|---|
| `src/domain/pluralize.rs` | Implementa os dois `todo!()` |
| `src/domain/conflict.rs` | Recebe `detect_conflict_in` |
| `src/app/model.rs` | `PluralState` novo, `SuggestingPlural` em `AppFlow`, `flexao_index` sai de `AddEntryState` |
| `src/app/message.rs` | `PreviousSuggestion`, `NextSuggestion`, `PreviousFlexao` |
| `src/app/update.rs` | `ConfirmEntry` roteia por categoria; ramos do passo de plural; `AdvanceFlexao`/`SkipFlexao` reescritas |
| `src/app/input.rs` | `map_plural_key` e ramo novo no `map_key` |
| `src/ui/widgets/suggestion_column.rs` | Novo |
| `src/ui/widgets/mod.rs` | Exporta `suggestion_column` |
| `src/ui/screens/plural_step.rs` | Novo |
| `src/ui/screens/mod.rs` | Exporta `plural_step` |
| `src/ui/view.rs` | Ramo de `SuggestingPlural` |
