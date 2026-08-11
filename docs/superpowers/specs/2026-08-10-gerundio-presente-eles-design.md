# Gerúndio e Presente (eles) - Design

**Status:** aprovado (brainstorming)

**Requisitos:** RF-01.3, RF-01.5, RF-01.7 (esteira de flexões), RF-06.1, RF-06.2, RF-06.3 (padrões configuráveis), RNF-04 (motor parametrizável isolado). Estende o design de 2026-07-23 (conjugação verbal).

**Objetivo:** acrescentar duas flexões à esteira do verbo, `gerundio` (`{raiz}/*D`) e `presente_eles` (`{raiz}/A*BG`), e dar ao gerúndio três palavras candidatas navegáveis (`ando`/`endo`/`indo`), porque a terminação depende da conjugação do verbo e a esteira nem sempre tem o infinitivo preenchido para deduzi-la.

---

## 1. Evidência do dicionário pessoal

Levantamento em `consp-dict.json` (57k, dicionário real do usuário):

| fato | evidência |
|---|---|
| gerúndio é toque próprio `/*D` | 356 entradas; `SABG/*D` = examinando, `-R/*D` = reclamando |
| raiz é o `presente_eu` | `SABG` = examino, `-R` = reclamo, encaixando no motor atual sem mudança |
| distribuição das terminações | `ando` 255, `endo` 61, `indo` 41 |
| particípio é outra coisa | `SABGD` = examinado (D colado à raiz, sem `/`); fora de escopo |
| `-am` ainda não tem forma boa | única entrada `SABG/ABG` = examinam, gravada como teste |

`/*D` é o toque final mais frequente do dicionário inteiro (347 ocorrências), à frente de `KTAD` (28) e `AR` (26). Daí a posição alta do passo na esteira.

**Asterisco em `-am`:** `/ABG` sem asterisco colide com **amigo** (`ABG`), que aparece com frequência em frase corrida, então a flexão leva asterisco. A ordem canônica do meio é `A O * E U`, logo o asterisco vem **depois** do `A`: o toque é `A*BG`, não `*ABG`. (`*EBG` continua correto porque o `E` vem depois do asterisco.) A entrada legada `SABG/ABG` é do dicionário pessoal do usuário, não do repositório, e não é migrada por este trabalho.

---

## 2. Paradigma default (13 flexões)

| # | nome | palavra | esteno |
|---|---|---|---|
| 1 | presente_eu | `{raiz}` | `{raiz}` |
| 2 | presente_ele | `{^raiz}a` | `*{raiz}` |
| 3 | infinitivo | `{^raiz}ar` | `{raiz}/AR` |
| **4** | **gerundio** | `{^raiz}ando` · `{^raiz}endo` · `{^raiz}indo` | `{raiz}/*D` |
| 5 | preterito_eu | `{^raiz}ei` | `{raiz}/*EU` |
| 6 | preterito_ele | `{^raiz}ou` | `{raiz}/O*U` |
| 7 | futuro_ele | `{^raiz}ará` | `{raiz}/RA*` |
| 8 | futuro_eles | `{^raiz}arão` | `{raiz}/RAO` |
| 9 | futuro_preterito | `{^raiz}aria` | `{raiz}/RAEU` |
| 10 | mais_que_perfeito | `{^raiz}ara` | `{raiz}/A*R` |
| 11 | imperfeito_subjuntivo | `{^raiz}asse` | `{raiz}/AZ` |
| **12** | **presente_eles** | `{^raiz}am` | `{raiz}/A*BG` |
| 13 | subjuntivo_eles | `{^raiz}em` | `{raiz}/*EBG` |

`gerundio` fica logo depois do `infinitivo` por ser o toque mais usado. `presente_eles` fica colado em `subjuntivo_eles`, o par `-am`/`-em`. O nome `presente_eles` não colide com o `subjuntivo_eles` já existente.

Conferência com a raiz `examino` / `SABG`: passo 4 gera `SABG/*D` e passo 12 gera `SABG/A*BG`.

---

## 3. Config: `palavra` aceita string ou lista

```toml
[[conjugacao.flexao]]
habilitado = true
nome = "gerundio"
palavra = ["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
esteno = "{raiz}/*D"
```

```rust
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum PalavraTemplate {
    Uma(String),
    Varias(Vec<String>),
}
```

`FlexaoConfig.palavra` passa de `String` para `PalavraTemplate`. O `untagged` mantém compatível todo config que já use string, e `resolve_conjugation_table` normaliza para `Vec<String>` ao montar os slots.

A alternativa descartada era tratar o gerúndio como regra especial em Rust. A lista no config não abre exceção no motor e, de brinde, qualquer flexão passa a poder ter alternativas só editando o TOML (`infinitivo` com `ar`/`er`/`ir`, por exemplo). Nada além do gerúndio ganha alternativas agora.

---

## 4. Motor (`domain::conjugation`)

```rust
pub struct FlexaoSlot {
    pub name: String,
    pub word_templates: Vec<String>,
    pub steno_template: String,
}

pub struct Flexao {
    pub slot: String,
    pub words: Vec<String>,
    pub steno: String,
}
```

`word_template: String` vira `word_templates: Vec<String>`; `Flexao.word` vira `Flexao.words`, com `words[0]` sendo a sugestão pré-preenchida. O esteno segue string única: é determinístico por flexão.

`conjugate` expande cada template da lista com a mesma regra de `^` de hoje (conta os `^` iniciais, apaga N caracteres do fim da raiz, cola o literal).

Construtores:

```rust
FlexaoSlot::new(nome, "{^raiz}ei", "{raiz}/*EU")
FlexaoSlot::with_alternatives(nome, &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"], "{raiz}/*D")
```

`new` mantém as 12 linhas de candidata única enxutas no `Default`.

`validate` passa a exigir `{raiz}` em **cada** template da lista e rejeita lista vazia. Os dois casos reusam `ConjugationError::MissingRoot`; a mensagem de boot em `main.rs` passa a ser "a flexão \"{nome}\" tem template vazio ou sem {raiz}", cobrindo também o template de esteno, que dispara o mesmo erro. Nenhuma variante de erro nova.

**Esteno não muda.** `expand_steno` canonicaliza só o primeiro toque e anexa o resto verbatim, então `{raiz}/*D` e `{raiz}/A*BG` já saem certos com o código atual.

---

## 5. Esteira (UI)

`ConjugationState` ganha dois campos, espelhando `PluralState` mas só do lado da palavra:

```rust
pub word_candidates: Vec<String>,
pub word_index: usize,
```

**`load_step`:** hoje quatro pontos carregam um passo repetindo o mesmo par de linhas (`start_conjugation`, `advance_conjugation`, o braço `PreviousConjugacao` e a reconstrução da esteira em `activate_review`). Com candidatas cada um viraria quatro linhas. Extrair `load_step(state)`, que preenche esteno, palavra, candidatas e índice a partir de `flexoes[index]`, e fazer os quatro chamarem. Um passo com mais de uma candidata chega com o campo palavra já focado, para que as teclas de sugestão funcionem sem precisar de `Tab`.

**Teclas:** `map_conjugation_key` ganha Ctrl+↓ e Ctrl+↑ mapeando para `NextSuggestion` e `PreviousSuggestion`, mensagens que já existem para o plural.

**Reducer:** `move_suggestion` ganha o braço `ConjugatingVerb`, agindo só no campo palavra; com foco no esteno é no-op. O `recompute_conflicts` no fim da função já cobre o braço novo, então navegar entre candidatas reavalia conflito na hora.

**Tela** (`ui/screens/conjugation_step.rs`): a `SuggestionColumn` entra no espaçador `Min(0)` que a tela já reserva, alinhada à metade direita (a do campo palavra), e **só é renderizada quando há mais de uma candidata**. Nos 12 passos de candidata única a tela fica idêntica à de hoje. O `HINT` ganha `Sugestões: Ctrl+↑/↓` nesses mesmos casos, com a redação do passo de plural.

Navegar sobrescreve o campo, igual ao plural; editando à mão, nenhuma candidata fica marcada, porque o marcador compara o texto atual com a lista. Aceitar, pular e voltar não mudam de comportamento.

---

## 6. Testes

**Domínio** (`tests/conjugation.rs`): `conjugate` devolve `words` na ordem declarada; o default tem 13 slots na ordem da seção 2; raiz `examino`/`SABG` produz `SABG/*D` com as três palavras e `SABG/A*BG` = examinam; `validate` rejeita lista vazia e lista com qualquer template sem `{raiz}`.

**Config** (`tests/config.rs`): `palavra` string segue parseando; `palavra` lista parseia para as três; o teste existente de "exemplo shipado == default" passa a cobrir os 13 blocos.

**App** (`tests/tea_transitions.rs`): o passo de gerúndio carrega 3 candidatas com índice 0; Ctrl+↓ troca a palavra e não mexe no esteno; Ctrl+↓ com foco no esteno é no-op; Ctrl+← recarrega as candidatas do passo anterior; conflito recalcula ao navegar.

**UI** (TestBackend): coluna e hint `Ctrl+↑/↓` aparecem no passo de gerúndio e somem nos demais; pipeline real KeyEvent → map → update → render.

---

## 7. Documentação

- `config.example.toml`: 13 blocos, espelhando o `Default`, com `palavra` em lista no gerúndio.
- `docs/anotacoes.md`: seção nova para o gerúndio `/*D`, distinta da §20 (particípio `-D`, colado à raiz); nota na §25 de que `-am` também leva asterisco, no toque `A*BG`.

---

## Fora de escopo

- **Particípio passado** (`SABGD`): sufixo colado à raiz, não é toque separado; o motor hoje só compõe por `/`.
- **Tabelas -er/-ir** para os outros 11 passos: o config já permite alternativas em qualquer flexão, é edição de TOML quando o usuário quiser.
- **Migrar a entrada legada** `SABG/ABG` do dicionário pessoal: arquivo do usuário, não do repositório.
- **RF-04.1 forma reduzida:** segue adiado.
