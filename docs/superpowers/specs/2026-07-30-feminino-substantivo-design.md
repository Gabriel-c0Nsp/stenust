# Feminino de substantivo - design

**Objetivo:** depois da entrada base de um substantivo, oferecer a forma
feminina (pulavel) e, se aceita, tambem a forma feminina pluralizada.
Estende a esteira transacional de substantivo (base -> plural) do artificio
de Feminilizacao (`docs/anotacoes.md`).

## Escopo

Para um substantivo `Doutor` / `KTR`, a esteira pode produzir ate 4 entradas:

| forma | palavra | esteno |
|-------|---------|--------|
| base | Doutor | KTR (digitado pelo usuario) |
| feminino | Doutora | add_asterisk(KTR) |
| plural do base | Doutores | pluralize_steno(KTR) |
| plural do feminino | Doutoras | pluralize_steno(feminino) |

O esteno feminino sai de `add_asterisk` (star na posicao canonica do meio,
depois de todas as teclas esquerdas); os plurais saem das regras de
`pluralize_steno` ja existentes.

Fora de escopo: irregulares (o->a e +a cobrem o comum; resto o usuario
edita ou pula), feminino de verbo (ja existe via `presente_ele`), feminino
de multiplos toques (add_asterisk assume toque unico, como no verbo).

## 1. Dominio: `domain::feminize` (funcoes puras)

Modulo novo `src/domain/feminize.rs`, registrado em `domain/mod.rs`.

```rust
pub fn feminize_word(word: &str) -> Option<String> {
    let last = word.chars().last()?;
    match last.to_ascii_lowercase() {
        'a' => None,                                   // ja feminino, sem sugestao
        'o' => {
            let mut s: String = word.chars().take(word.chars().count() - 1).collect();
            s.push('a');
            Some(s)                                    // gato -> gata
        }
        _ => Some(format!("{word}a")),                 // Doutor -> Doutora
    }
}

pub fn feminize_steno(steno: &str) -> String {
    add_asterisk(steno)                                // KTR -> KT*R, reusa o operador
}
```

Corte de sufixo por **caractere** (multibyte), nunca por byte. Comparacao
do ultimo char por `to_ascii_lowercase` (nao-ascii passa intacto). `'a'`
final -> `None` faz o passo feminino sumir (vai direto pro plural do base).

Testes (`tests/feminization.rs`): `Doutor->Doutora`, `professor->professora`,
`gato->gata`, `menino->menina`, `menina->None`, `Maria->None`, `""->None`,
`feminize_steno("-R")=="*R"`, `feminize_steno("SABG")=="SA*BG"` (valores ja
verificados em `tests/steno_canonical.rs`).

## 2. Fluxo (maquina de estados)

```
AddingEntry (Noun)
  --ConfirmEntry--> empilha base em pending
     feminize_word(base) == Some -> SuggestingFeminine   (passo feminino)
     feminize_word(base) == None -> SuggestingPlural(base, next=None)
SuggestingFeminine
  --Enter (aceita)--> empilha feminino -> SuggestingPlural(base, next=Some(feminino))
  --Ctrl-> (pula)---> SuggestingPlural(base, next=None)
  --Ctrl-< (volta)--> AddingEntry(base)      limpa pending
  --Esc------------> AddMenu                  limpa pending
SuggestingPlural (1o passo = plural do base)
  --Enter/Ctrl-> --> empilha (ou nao) o plural
     next == Some(fem) -> SuggestingPlural(fem, next=None)   (2o passo)
     next == None ------> ReviewingBatch
  --Ctrl-< --------> AddingEntry(base)        limpa pending
SuggestingPlural (2o passo = plural do feminino, next=None)
  --Enter/Ctrl-> --> ReviewingBatch
  --Ctrl-< --------> AddingEntry(base)        limpa pending
```

"Voltar" (`Ctrl-<`) em qualquer passo = **reeditar o base**: limpa o lote em
andamento e volta pro editor com o base. Consistente com o "Voltar a Editar"
do verbo (reconstrucao limpa) e simples de raciocinar. Perde as sugestoes em
voo de proposito.

## 3. Estado (`app::model`)

Nova variante:

```rust
AppFlow::SuggestingFeminine(FeminineState)

pub struct FeminineState {
    pub steno: TextInput,
    pub translation: TextInput,
    pub focused: AddField,
    pub base: (String, String),   // (esteno_base, palavra_base)
}
```

`PluralState` ganha dois campos:

```rust
pub base: (String, String),                 // base do substantivo, pra Voltar
pub next_singular: Option<(String, String)>, // proximo singular a pluralizar (o feminino)
```

`base` guardado explicito (nao `pending[0]`) pra nao repetir o bug do verbo,
onde reconstruir de `pending[0]` deu forma errada. `next_singular` = `Some`
so quando o feminino foi aceito; `None` em todo passo de plural que nao tem
continuacao.

## 4. Transicoes (`app::update`)

**`ConfirmEntry`, ramo `WordCategory::Noun`:** empilha base; entao
`match feminize_word(&base_word)`: `Some(fw)` -> `SuggestingFeminine` com
`steno = feminize_steno(base_steno)`, `translation = fw`, `base =
(base_steno, base_word)`; `None` -> `SuggestingPlural` semeado do base com
`next_singular = None`, `base = (base_steno, base_word)`.

**`AdvanceFeminino` (Enter):** le `steno`/`translation` dos campos (feminino
possivelmente editado); `incomplete` se algum vazio; `clash =
detect_conflict_in(dict, pending, steno, translation)`. `Some` -> mostra
conflito; `None && incomplete` -> nada; `None` -> limpa conflito, empilha
`Entry(steno, translation)`, vai pro `SuggestingPlural` do base com
`next_singular = Some((steno, translation))` (o feminino aceito) e `base`
herdado.

**`SkipFeminino` (Ctrl->):** limpa conflito, `SuggestingPlural` do base com
`next_singular = None`, `base` herdado.

**`PreviousFeminino` (Ctrl-<):** `pending.clear()`, limpa conflito,
`AddingEntry` com `base` pre-preenchido, `category = Some(Noun)`.

**`AdvanceFlexao` (aceita plural) - modificado:** apos empilhar o plural,
`match state.next_singular`: `Some((s, w))` -> `SuggestingPlural` semeado de
`(s, w)` com `next_singular = None` e `base = state.base`; `None` ->
`ReviewingBatch`.

**`SkipFlexao` (pula plural) - modificado:** mesmo desvio por
`next_singular`: `Some` -> proximo `SuggestingPlural`; `None` ->
`ReviewingBatch`.

**`PreviousFlexao` (Ctrl-< no plural) - modificado:** `pending.clear()`,
`AddingEntry` com `state.base` pre-preenchido, `category = state.category`.
(Substitui o `pending.pop()` atual, incorreto no fluxo multi-passo.)

**`Cancel` (Esc):** adiciona `SuggestingFeminine(_)` aos dois arms (o de
`pending.clear()` e o de destino) -> `AddMenu` + limpa pending, igual
plural/verbo.

**`recompute_conflicts`:** arm `SuggestingFeminine(state)` ->
`detect_conflict_in(dict, pending, steno, translation)` (mesmo haystack do
plural: dicionario uniao pending, pega colisao base/feminino/plurais do lote).

**`activate_review`, "Voltar a Editar" de substantivo - simplificado:** limpa
pending, `AddingEntry` com o base (`pending.first()` capturado antes do
clear; vazio -> editor default). Uniformiza com o Voltar do verbo e com o
`Ctrl-<`. Substitui a logica granular atual de `pop` + re-entrar no plural.
`pending.first()` e seguro aqui porque o substantivo **sempre** empilha o
base primeiro e incondicionalmente (ao contrario do verbo, onde
`presente_eu` podia ser pulado e por isso `pending[0]` dava a forma errada).

**`plural_state` - assinatura nova:**
```rust
fn plural_state(
    steno: &str, translation: &str, category: Option<WordCategory>,
    base: (String, String), next_singular: Option<(String, String)>,
) -> PluralState
```
Atualizar todos os sitios de chamada.

## 5. Entrada (`app::input`) e mensagens

Mensagens novas em `app::message`: `AdvanceFeminino`, `SkipFeminino`,
`PreviousFeminino`.

`map_feminine_key` (espelha `map_conjugation_key`): com `CONTROL` -> `Right`
= `SkipFeminino`, `Left` = `PreviousFeminino`; senao `Enter` =
`AdvanceFeminino`, `Tab` = `ToggleField`, teclas de edicao -> `EditInput`,
`Esc` = `Cancel`, `Char(c)` -> `EditInput(Insert(c))`.

`map_key`: arm `SuggestingFeminine(_) => map_feminine_key(key)`.

`EditInput` e `ToggleField` em `update`: adicionar arm `SuggestingFeminine`
igual aos de `AddingEntry`/`ConjugatingVerb`.

Exaustividade: `map_key` e `view` continuam **sem** `_ =>`; todo novo arm e
explicito.

## 6. UI (`ui/screens/feminine_step.rs`)

Tela nova espelhando `conjugation_step` (campo unico, ja com o layout
corrigido: espacador `Min(0)` antes de warn/campos, campos no rodape).
Casa `AppFlow::SuggestingFeminine`. Rotulo: `Sugestao (feminino): {palavra}`.
Dica: `Aceitar: <Enter>  Pular: Ctrl+->  Voltar: Ctrl+<-  Campo: <Tab>
Abortar: <Esc>`. Warn de conflito igual as outras telas. `view` roteia
`SuggestingFeminine -> feminine_step::render`.

Strings de UI em portugues com acento.

## 7. Testes

- `tests/feminization.rs`: as funcoes puras (secao 1).
- `tea_transitions`: Noun -> ConfirmEntry cria `SuggestingFeminine` com
  feminino pre-preenchido; palavra terminada em `a` pula direto pro plural;
  aceitar feminino -> plural do base com `next_singular` setado; pular
  feminino -> plural do base sem continuacao; plural do base com
  `next_singular` -> segundo plural; sem -> review; `Ctrl-<` em feminino e em
  plural limpa pending e volta pro editor com o base; Esc em feminino ->
  AddMenu + pending vazio; conflito do feminino contra o base do lote.
- `ui_widgets`: `feminine_step` renderiza os campos no rodape e a dica;
  ripple das construcoes de `PluralState` (campos novos) nos testes
  existentes.
- Regressao: fluxo Noun sem feminino (palavra em `a`) continua identico ao
  de hoje.
