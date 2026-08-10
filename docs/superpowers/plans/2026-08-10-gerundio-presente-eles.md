# Gerúndio e Presente (eles) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** acrescentar as flexões `gerundio` (`{raiz}/*D`) e `presente_eles` (`{raiz}/A*BG`) à esteira do verbo, com três palavras candidatas navegáveis no gerúndio (`ando`/`endo`/`indo`).

**Architecture:** o motor de conjugação passa a produzir uma lista de palavras por flexão em vez de uma só (`Flexao.words`), alimentada por uma lista de templates no slot (`FlexaoSlot.word_templates`). O `config.toml` ganha a forma de lista em `palavra` via enum `untagged` do serde, mantendo compatível o formato string. A esteira reusa a `SuggestionColumn` e as mensagens `NextSuggestion`/`PreviousSuggestion` que já existem no passo de plural, e os quatro pontos que carregam um passo passam por um único `load_step`.

**Tech Stack:** Rust 2024, ratatui 0.30, serde 1.0 (derive), toml 0.8, crossterm 0.29.

**Spec:** `docs/superpowers/specs/2026-08-10-gerundio-presente-eles-design.md`

## Global Constraints

- Todos os comandos `cargo` rodam de dentro de `stenust/` (diretório do pacote).
- Sem em dash (—) em código ou comentário. Hífen, vírgula ou reescreva.
- Evitar comentários. Nomes claros, funções curtas. Comentar só o genuinamente obscuro.
- Commits em Conventional Commits (`<tipo>(<escopo>): <descrição>`), validados por hook `commit-msg`. Tipos: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `build`, `ci`, `perf`, `revert`.
- Nunca creditar Claude em commit, PR ou doc. Nunca dar `git add` em `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/`.
- Ordem canônica das teclas do toque: `esquerda: S K T F P L R`, `meio: A O * E U`, `direita: R W B P G H T S D Z`. O asterisco fica **entre O e E**, por isso o toque de `-am` é `A*BG` e não `*ABG`.
- O layout brasileiro não tem tecla M: M se escreve `BG`.
- Rodar `cargo fmt` e `cargo clippy` antes de cada commit.

---

### Task 1: Motor aceita múltiplos templates de palavra

**Files:**
- Modify: `stenust/src/domain/conjugation.rs`
- Modify: `stenust/src/app/update.rs:356`, `:464`, `:583`, `:603`
- Modify: `stenust/src/main.rs:83-85`
- Test: `stenust/tests/conjugation.rs`
- Test: `stenust/tests/tea_transitions.rs:1229`

**Interfaces:**
- Consumes: nada de tarefas anteriores.
- Produces:
  - `FlexaoSlot { name: String, word_templates: Vec<String>, steno_template: String }` (campos públicos)
  - `FlexaoSlot::new(name: impl Into<String>, word_template: impl Into<String>, steno_template: impl Into<String>) -> FlexaoSlot`
  - `FlexaoSlot::with_alternatives(name: impl Into<String>, word_templates: &[&str], steno_template: impl Into<String>) -> FlexaoSlot`
  - `Flexao { slot: String, words: Vec<String>, steno: String }`
  - `ConjugationTable::validate(&self) -> Result<(), ConjugationError>` rejeitando `word_templates` vazio com `ConjugationError::MissingRoot(nome)`

- [ ] **Step 1: Reescrever os testes do motor para a forma plural e cobrir alternativas**

Em `stenust/tests/conjugation.rs`, trocar os três usos de `.word` por `.words` e acrescentar três testes.

Substituir a linha 18:

```rust
        .map(|flexao| (flexao.word.as_str(), flexao.steno.as_str()))
```

por:

```rust
        .map(|flexao| (flexao.words[0].as_str(), flexao.steno.as_str()))
```

Substituir as linhas 37 e 39:

```rust
    assert_eq!(slot(&flexoes, "presente_eu").word, "reclamo");
    assert_eq!(slot(&flexoes, "presente_eu").steno, "-R");
    assert_eq!(slot(&flexoes, "preterito_eu").word, "reclamei");
```

por:

```rust
    assert_eq!(slot(&flexoes, "presente_eu").words, vec!["reclamo"]);
    assert_eq!(slot(&flexoes, "presente_eu").steno, "-R");
    assert_eq!(slot(&flexoes, "preterito_eu").words, vec!["reclamei"]);
```

Substituir a linha 53:

```rust
    assert_eq!(slot(&flexoes, "preterito_eles").word, "examinaram");
```

por:

```rust
    assert_eq!(slot(&flexoes, "preterito_eles").words, vec!["examinaram"]);
```

Acrescentar ao fim do arquivo:

```rust
#[test]
fn a_slot_with_alternatives_expands_every_word_template() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives(
            "gerundio",
            &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
            "{raiz}/*D",
        )],
    };

    let flexoes = conjugate(&table, "examino", "SABG");

    assert_eq!(
        slot(&flexoes, "gerundio").words,
        vec!["examinando", "examinendo", "examinindo"]
    );
    assert_eq!(slot(&flexoes, "gerundio").steno, "SABG/*D");
}

#[test]
fn validate_rejects_a_slot_without_any_word_template() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives("vazio", &[], "{raiz}/*D")],
    };

    assert_eq!(
        table.validate(),
        Err(ConjugationError::MissingRoot("vazio".to_string()))
    );
}

#[test]
fn validate_rejects_alternatives_when_one_of_them_lacks_the_root() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives(
            "gerundio",
            &["{^raiz}ando", "endo"],
            "{raiz}/*D",
        )],
    };

    assert_eq!(
        table.validate(),
        Err(ConjugationError::MissingRoot("gerundio".to_string()))
    );
}
```

- [ ] **Step 2: Rodar os testes e ver falhar**

Run: `cargo test --test conjugation`
Expected: FAIL na compilação, com `no field 'words' on type 'Flexao'` e `no function or associated item named 'with_alternatives' found for struct 'FlexaoSlot'`.

- [ ] **Step 3: Pluralizar o motor**

Em `stenust/src/domain/conjugation.rs`, substituir o bloco das linhas 5 a 54 por:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlexaoSlot {
    pub name: String,
    pub word_templates: Vec<String>,
    pub steno_template: String,
}

impl FlexaoSlot {
    pub fn new(
        name: impl Into<String>,
        word_template: impl Into<String>,
        steno_template: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            word_templates: vec![word_template.into()],
            steno_template: steno_template.into(),
        }
    }

    pub fn with_alternatives(
        name: impl Into<String>,
        word_templates: &[&str],
        steno_template: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            word_templates: word_templates
                .iter()
                .map(|template| template.to_string())
                .collect(),
            steno_template: steno_template.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConjugationTable {
    pub slots: Vec<FlexaoSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flexao {
    pub slot: String,
    pub words: Vec<String>,
    pub steno: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConjugationError {
    DuplicateSlot(String),
    MissingRoot(String),
}

pub fn conjugate(table: &ConjugationTable, raiz_word: &str, raiz_steno: &str) -> Vec<Flexao> {
    table
        .slots
        .iter()
        .map(|slot| Flexao {
            slot: slot.name.clone(),
            words: slot
                .word_templates
                .iter()
                .map(|template| expand_word(template, raiz_word))
                .collect(),
            steno: expand_steno(&slot.steno_template, raiz_steno),
        })
        .collect()
}
```

No mesmo arquivo, substituir o corpo de `validate` (linhas 98 a 109) por:

```rust
    pub fn validate(&self) -> Result<(), ConjugationError> {
        let mut seen = HashSet::new();
        for slot in &self.slots {
            if !seen.insert(slot.name.as_str()) {
                return Err(ConjugationError::DuplicateSlot(slot.name.clone()));
            }
            let word_ok = !slot.word_templates.is_empty()
                && slot
                    .word_templates
                    .iter()
                    .all(|template| has_root(template));
            if !word_ok || !has_root(&slot.steno_template) {
                return Err(ConjugationError::MissingRoot(slot.name.clone()));
            }
        }
        Ok(())
    }
```

- [ ] **Step 4: Ajustar os consumidores para a primeira palavra**

Em `stenust/src/app/update.rs`, quatro trocas mecânicas. Linha 356:

```rust
                state.translation = TextInput::new(flexao.word.clone());
```

vira:

```rust
                state.translation =
                    TextInput::new(flexao.words.first().cloned().unwrap_or_default());
```

Linha 464:

```rust
                                translation: TextInput::new(first.word),
```

vira:

```rust
                                translation: TextInput::new(
                                    first.words.first().cloned().unwrap_or_default(),
                                ),
```

Linha 583:

```rust
        translation: TextInput::new(first.word),
```

vira:

```rust
        translation: TextInput::new(first.words.first().cloned().unwrap_or_default()),
```

Linha 603:

```rust
            state.translation = TextInput::new(flexao.word.clone());
```

vira:

```rust
            state.translation =
                TextInput::new(flexao.words.first().cloned().unwrap_or_default());
```

Essas quatro linhas viram uma chamada única a `load_step` na Task 4; aqui só mantêm o crate compilando.

Em `stenust/src/main.rs`, substituir as linhas 83 a 85:

```rust
        ConjugationError::MissingRoot(name) => {
            format!("a flexão \"{name}\" tem um template sem {{raiz}}")
        }
```

por:

```rust
        ConjugationError::MissingRoot(name) => {
            format!("a flexão \"{name}\" tem template vazio ou sem {{raiz}}")
        }
```

Em `stenust/tests/tea_transitions.rs`, linha 1229:

```rust
                state.flexoes[0].word, "reclamo",
```

vira:

```rust
                state.flexoes[0].words[0], "reclamo",
```

- [ ] **Step 5: Rodar a suíte inteira**

Run: `cargo test`
Expected: PASS, incluindo os três testes novos de `tests/conjugation.rs`.

- [ ] **Step 6: Lint, format e commit**

```bash
cargo fmt
cargo clippy
git add stenust/src/domain/conjugation.rs stenust/src/app/update.rs stenust/src/main.rs stenust/tests/conjugation.rs stenust/tests/tea_transitions.rs
git commit -m "refactor(conjugation): let a flexão carry several word templates"
```

---

### Task 2: `palavra` aceita string ou lista no config

**Files:**
- Modify: `stenust/src/config.rs:21-28`, `:38-44`
- Test: `stenust/tests/config.rs`

**Interfaces:**
- Consumes: `FlexaoSlot { name, word_templates, steno_template }` da Task 1.
- Produces:
  - `stenust::config::PalavraTemplate` com variantes `Uma(String)` e `Varias(Vec<String>)`
  - `PalavraTemplate::templates(&self) -> Vec<String>`
  - `FlexaoConfig.palavra: PalavraTemplate`

- [ ] **Step 1: Escrever os testes de parsing**

Acrescentar ao fim de `stenust/tests/config.rs`:

```rust
#[test]
fn a_single_word_template_string_still_parses() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "preterito_eu"
palavra = "{^raiz}ei"
esteno = "{raiz}/*EU"
"#;
    let config = Config::parse(toml).unwrap();
    let table = resolve_conjugation_table(&config).unwrap();

    assert_eq!(table.slots[0].word_templates, vec!["{^raiz}ei"]);
}

#[test]
fn a_list_of_word_templates_parses_into_alternatives() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "gerundio"
palavra = ["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
esteno = "{raiz}/*D"
"#;
    let config = Config::parse(toml).unwrap();
    let table = resolve_conjugation_table(&config).unwrap();

    assert_eq!(
        table.slots[0].word_templates,
        vec!["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
    );
}

#[test]
fn an_empty_word_template_list_is_rejected() {
    let toml = r#"
[[conjugacao.flexao]]
nome = "x"
palavra = []
esteno = "{raiz}/*D"
"#;
    let config = Config::parse(toml).unwrap();

    assert_eq!(
        resolve_conjugation_table(&config),
        Err(ConjugationError::MissingRoot("x".to_string()))
    );
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test config`
Expected: `a_single_word_template_string_still_parses` PASSA (formato antigo). `a_list_of_word_templates_parses_into_alternatives` e `an_empty_word_template_list_is_rejected` FALHAM no `Config::parse(toml).unwrap()`, com `invalid type: sequence, expected a string`.

- [ ] **Step 3: Introduzir `PalavraTemplate`**

Em `stenust/src/config.rs`, substituir as linhas 21 a 28:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FlexaoConfig {
    #[serde(default = "default_true")]
    pub habilitado: bool,
    pub nome: String,
    pub palavra: String,
    pub esteno: String,
}
```

por:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged, expecting = "palavra deve ser uma string ou uma lista de strings")]
pub enum PalavraTemplate {
    Uma(String),
    Varias(Vec<String>),
}

impl PalavraTemplate {
    pub fn templates(&self) -> Vec<String> {
        match self {
            Self::Uma(template) => vec![template.clone()],
            Self::Varias(templates) => templates.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FlexaoConfig {
    #[serde(default = "default_true")]
    pub habilitado: bool,
    pub nome: String,
    pub palavra: PalavraTemplate,
    pub esteno: String,
}
```

`untagged` faz o serde tentar as variantes em ordem, ficando com a primeira que casar: string vira `Uma`, lista vira `Varias`, inclusive a lista vazia. O `expecting` existe porque, sem ele, um `palavra = 42` produz mensagem de erro inútil.

Na mesma passada, substituir as linhas 38 a 44:

```rust
    let slots = config
        .conjugacao
        .flexao
        .iter()
        .filter(|f| f.habilitado)
        .map(|f| FlexaoSlot::new(&f.nome, &f.palavra, &f.esteno))
        .collect();
```

por:

```rust
    let slots = config
        .conjugacao
        .flexao
        .iter()
        .filter(|f| f.habilitado)
        .map(|f| FlexaoSlot {
            name: f.nome.clone(),
            word_templates: f.palavra.templates(),
            steno_template: f.esteno.clone(),
        })
        .collect();
```

- [ ] **Step 4: Rodar a suíte**

Run: `cargo test`
Expected: PASS. Se o compilador reclamar de `FlexaoSlot` importado sem uso, ele segue em uso como literal de struct; nesse caso o aviso é de outra coisa e precisa ser lido.

- [ ] **Step 5: Lint, format e commit**

```bash
cargo fmt
cargo clippy
git add stenust/src/config.rs stenust/tests/config.rs
git commit -m "feat(config): accept a list of word templates per flexão"
```

---

### Task 3: Paradigma de 13 flexões, exemplo e anotações

**Files:**
- Modify: `stenust/src/domain/conjugation.rs` (bloco `impl Default for ConjugationTable`)
- Modify: `stenust/config.example.toml`
- Modify: `docs/anotacoes.md` (seção 25 e nova seção 45)
- Test: `stenust/tests/conjugation.rs`

**Interfaces:**
- Consumes: `FlexaoSlot::with_alternatives` (Task 1), `PalavraTemplate` (Task 2).
- Produces: `ConjugationTable::default()` com 13 slots, nesta ordem: `presente_eu`, `presente_ele`, `infinitivo`, `gerundio`, `preterito_eu`, `preterito_ele`, `futuro_ele`, `futuro_eles`, `futuro_preterito`, `mais_que_perfeito`, `imperfeito_subjuntivo`, `presente_eles`, `subjuntivo_eles`.

- [ ] **Step 1: Escrever o teste do paradigma**

Acrescentar ao fim de `stenust/tests/conjugation.rs`:

```rust
#[test]
fn the_default_table_covers_gerundio_and_presente_eles() {
    let table = ConjugationTable::default();
    let names: Vec<&str> = table.slots.iter().map(|slot| slot.name.as_str()).collect();

    assert_eq!(
        names,
        vec![
            "presente_eu",
            "presente_ele",
            "infinitivo",
            "gerundio",
            "preterito_eu",
            "preterito_ele",
            "futuro_ele",
            "futuro_eles",
            "futuro_preterito",
            "mais_que_perfeito",
            "imperfeito_subjuntivo",
            "presente_eles",
            "subjuntivo_eles",
        ]
    );

    let flexoes = conjugate(&table, "examino", "SABG");
    assert_eq!(slot(&flexoes, "gerundio").steno, "SABG/*D");
    assert_eq!(
        slot(&flexoes, "gerundio").words,
        vec!["examinando", "examinendo", "examinindo"]
    );
    assert_eq!(slot(&flexoes, "presente_eles").steno, "SABG/A*BG");
    assert_eq!(slot(&flexoes, "presente_eles").words, vec!["examinam"]);
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test conjugation the_default_table_covers_gerundio_and_presente_eles`
Expected: FAIL no `assert_eq!` dos nomes, com a lista atual de 11 sem `gerundio` nem `presente_eles`.

- [ ] **Step 3: Estender o paradigma default**

Em `stenust/src/domain/conjugation.rs`, substituir o `vec![...]` inteiro de `impl Default for ConjugationTable` por:

```rust
            slots: vec![
                FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
                FlexaoSlot::new("presente_ele", "{^raiz}a", "*{raiz}"),
                FlexaoSlot::new("infinitivo", "{^raiz}ar", "{raiz}/AR"),
                FlexaoSlot::with_alternatives(
                    "gerundio",
                    &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
                    "{raiz}/*D",
                ),
                FlexaoSlot::new("preterito_eu", "{^raiz}ei", "{raiz}/*EU"),
                FlexaoSlot::new("preterito_ele", "{^raiz}ou", "{raiz}/O*U"),
                FlexaoSlot::new("futuro_ele", "{^raiz}ará", "{raiz}/RA*"),
                FlexaoSlot::new("futuro_eles", "{^raiz}arão", "{raiz}/RAO"),
                FlexaoSlot::new("futuro_preterito", "{^raiz}aria", "{raiz}/RAEU"),
                FlexaoSlot::new("mais_que_perfeito", "{^raiz}ara", "{raiz}/A*R"),
                FlexaoSlot::new("imperfeito_subjuntivo", "{^raiz}asse", "{raiz}/AZ"),
                FlexaoSlot::new("presente_eles", "{^raiz}am", "{raiz}/A*BG"),
                FlexaoSlot::new("subjuntivo_eles", "{^raiz}em", "{raiz}/*EBG"),
            ],
```

- [ ] **Step 4: Rodar a suíte e ver o exemplo shipado quebrar**

Run: `cargo test`
Expected: `the_default_table_covers_gerundio_and_presente_eles` PASSA; `example_config_matches_the_default_table` FALHA, porque `config.example.toml` ainda tem 11 blocos.

- [ ] **Step 5: Atualizar o exemplo shipado**

Substituir todo o conteúdo de `stenust/config.example.toml` por:

```toml
dictionary = "~/dicionario.json"

[[conjugacao.flexao]]
habilitado = true
nome = "presente_eu"
palavra = "{raiz}"
esteno = "{raiz}"

[[conjugacao.flexao]]
habilitado = true
nome = "presente_ele"
palavra = "{^raiz}a"
esteno = "*{raiz}"

[[conjugacao.flexao]]
habilitado = true
nome = "infinitivo"
palavra = "{^raiz}ar"
esteno = "{raiz}/AR"

[[conjugacao.flexao]]
habilitado = true
nome = "gerundio"
palavra = ["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
esteno = "{raiz}/*D"

[[conjugacao.flexao]]
habilitado = true
nome = "preterito_eu"
palavra = "{^raiz}ei"
esteno = "{raiz}/*EU"

[[conjugacao.flexao]]
habilitado = true
nome = "preterito_ele"
palavra = "{^raiz}ou"
esteno = "{raiz}/O*U"

[[conjugacao.flexao]]
habilitado = true
nome = "futuro_ele"
palavra = "{^raiz}ará"
esteno = "{raiz}/RA*"

[[conjugacao.flexao]]
habilitado = true
nome = "futuro_eles"
palavra = "{^raiz}arão"
esteno = "{raiz}/RAO"

[[conjugacao.flexao]]
habilitado = true
nome = "futuro_preterito"
palavra = "{^raiz}aria"
esteno = "{raiz}/RAEU"

[[conjugacao.flexao]]
habilitado = true
nome = "mais_que_perfeito"
palavra = "{^raiz}ara"
esteno = "{raiz}/A*R"

[[conjugacao.flexao]]
habilitado = true
nome = "imperfeito_subjuntivo"
palavra = "{^raiz}asse"
esteno = "{raiz}/AZ"

[[conjugacao.flexao]]
habilitado = true
nome = "presente_eles"
palavra = "{^raiz}am"
esteno = "{raiz}/A*BG"

[[conjugacao.flexao]]
habilitado = true
nome = "subjuntivo_eles"
palavra = "{^raiz}em"
esteno = "{raiz}/*EBG"
```

- [ ] **Step 6: Rodar a suíte de novo**

Run: `cargo test`
Expected: PASS, incluindo `example_config_matches_the_default_table`.

- [ ] **Step 7: Registrar as duas convenções nas anotações**

Em `docs/anotacoes.md`, substituir o cabeçalho e o corpo da seção 25 (linhas 293 a 304):

```markdown
## 25. Flexões com Asterisco — OU, RÁ, EM

> Assim como **OU** e **RÁ**, toda conjugação terminada em **EM** leva asterisco.

| Esteno | Resultado |
|--------|-----------|
| `-R/O*U` | reclamou |
| `-R/RA*` | reclamará |
| `-R/*EBG` | reclamem |
| `SAM/O*U` | examinou |
| `SAM/RA*` | examinará |
| `SAM/*EBG` | examinem |
```

por:

```markdown
## 25. Flexões com Asterisco — OU, RÁ, EM, AM

> Assim como **OU** e **RÁ**, toda conjugação terminada em **EM** leva asterisco.

> A terminação **AM** também leva, no toque `A*BG`: sem o asterisco, `ABG` é a palavra **amigo**, frequente em frase corrida. O asterisco fica depois do A porque a ordem do meio é `A O * E U`.

| Esteno | Resultado |
|--------|-----------|
| `-R/O*U` | reclamou |
| `-R/RA*` | reclamará |
| `-R/*EBG` | reclamem |
| `-R/A*BG` | reclamam |
| `SAM/O*U` | examinou |
| `SAM/RA*` | examinará |
| `SAM/*EBG` | examinem |
| `SABG/A*BG` | examinam |
```

E, no mesmo arquivo, inserir uma seção nova antes da linha final `*Fim das anotações.*`, logo após o bloco da seção 44:

```markdown
## 45. Sufixo *D — Gerúndio

> Toque próprio depois da raiz, e não sufixo colado. Não confundir com a seção 20, em que o `-D` **colado** à raiz faz o particípio passado (`SABGD` = examinado).

> A terminação varia com a conjugação do verbo: **ANDO**, **ENDO**, **INDO**. O esteno é o mesmo nos três casos.

| Esteno | Resultado |
|--------|-----------|
| `-R/*D` | reclamando |
| `SABG/*D` | examinando |
| `SKREW/*D` | escrevendo |
| `SKAOEU/*D` | discutindo |

---
```

- [ ] **Step 8: Lint, format e commit**

```bash
cargo fmt
cargo clippy
cargo test
git add stenust/src/domain/conjugation.rs stenust/config.example.toml stenust/tests/conjugation.rs docs/anotacoes.md
git commit -m "feat(conjugation): add gerundio and presente_eles to the default paradigm"
```

---

### Task 4: Estado, reducer e teclas das candidatas na esteira

**Files:**
- Modify: `stenust/src/app/model.rs:58-68`
- Modify: `stenust/src/app/update.rs` (`PreviousConjugacao`, `activate_review`, `start_conjugation`, `advance_conjugation`, `move_suggestion`)
- Modify: `stenust/src/app/input.rs:91-98`
- Test: `stenust/tests/tea_transitions.rs`
- Test: `stenust/tests/input_mapping.rs`

**Interfaces:**
- Consumes: `Flexao { slot, words, steno }` (Task 1), `FlexaoSlot::with_alternatives` (Task 1).
- Produces:
  - `ConjugationState.word_candidates: Vec<String>` e `ConjugationState.word_index: usize`
  - `fn load_step(state: &mut ConjugationState)` privado em `update.rs`, usado pelos quatro pontos que carregam um passo
  - Ctrl+↓ e Ctrl+↑ mapeados para `Message::NextSuggestion` e `Message::PreviousSuggestion` no fluxo `ConjugatingVerb`

- [ ] **Step 1: Escrever os testes de transição**

Acrescentar ao fim de `stenust/tests/tea_transitions.rs`:

```rust
fn gerundio_table() -> ConjugationTable {
    ConjugationTable {
        slots: vec![
            FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
            FlexaoSlot::with_alternatives(
                "gerundio",
                &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
                "{raiz}/*D",
            ),
        ],
    }
}

#[test]
fn the_gerundio_step_loads_every_candidate_word() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(
                state.word_candidates,
                vec!["reclamando", "reclamendo", "reclamindo"]
            );
            assert_eq!(state.word_index, 0);
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.steno.value(), "-R/*D");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn navigating_candidates_changes_the_word_and_leaves_the_steno_alone() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::ToggleField);
    let (m, _) = update(m, Message::NextSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamendo");
            assert_eq!(state.word_index, 1);
            assert_eq!(state.steno.value(), "-R/*D");
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn navigating_candidates_with_the_steno_focused_does_nothing() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let (m, _) = update(m, Message::NextSuggestion);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.word_index, 0);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}

#[test]
fn going_back_a_step_reloads_the_candidates_from_scratch() {
    let (m, _) = update(verb_model(gerundio_table()), Message::ConfirmEntry);
    let (m, _) = update(m, Message::AdvanceConjugacao);
    let m = apply(m, Message::ToggleField);
    let (m, _) = update(m, Message::NextSuggestion);
    let (m, _) = update(m, Message::PreviousConjugacao);
    let (m, _) = update(m, Message::AdvanceConjugacao);

    match m.flow {
        AppFlow::ConjugatingVerb(state) => {
            assert_eq!(state.word_index, 0);
            assert_eq!(state.translation.value(), "reclamando");
            assert_eq!(state.word_candidates.len(), 3);
        }
        other => panic!("esperado ConjugatingVerb, veio {other:?}"),
    }
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test tea_transitions`
Expected: FAIL na compilação, com `no field 'word_candidates' on type 'ConjugationState'`.

- [ ] **Step 3: Acrescentar os campos ao estado**

Em `stenust/src/app/model.rs`, substituir o struct das linhas 58 a 68 por:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConjugationState {
    pub flexoes: Vec<Flexao>,
    pub index: usize,
    pub decided: Vec<Option<Entry>>,
    pub steno: TextInput,
    pub translation: TextInput,
    pub word_candidates: Vec<String>,
    pub word_index: usize,
    pub focused: AddField,
    pub raiz_word: String,
    pub raiz_steno: String,
}
```

- [ ] **Step 4: Centralizar o carregamento de passo em `load_step`**

Em `stenust/src/app/update.rs`, acrescentar a função logo antes de `fn start_conjugation`:

```rust
fn load_step(state: &mut ConjugationState) {
    let Some(flexao) = state.flexoes.get(state.index) else {
        return;
    };
    state.steno = TextInput::new(flexao.steno.clone());
    state.translation = TextInput::new(flexao.words.first().cloned().unwrap_or_default());
    state.word_candidates = flexao.words.clone();
    state.word_index = 0;
}
```

Substituir `start_conjugation` inteira por:

```rust
fn start_conjugation(model: &mut Model, raiz_steno: &str, raiz_word: &str) {
    let flexoes = conjugate(&model.conjugation, raiz_word, raiz_steno);
    if flexoes.is_empty() {
        model.flow = AppFlow::AddMenu { selection: 0 };
        return;
    }
    let mut state = ConjugationState {
        flexoes,
        raiz_word: raiz_word.to_string(),
        raiz_steno: raiz_steno.to_string(),
        ..Default::default()
    };
    load_step(&mut state);
    model.flow = AppFlow::ConjugatingVerb(state);
    recompute_conflicts(model);
}
```

No braço `Message::PreviousConjugacao`, substituir:

```rust
                state.index -= 1;
                state.decided.pop();
                let flexao = &state.flexoes[state.index];
                state.steno = TextInput::new(flexao.steno.clone());
                state.translation =
                    TextInput::new(flexao.words.first().cloned().unwrap_or_default());
```

por:

```rust
                state.index -= 1;
                state.decided.pop();
                load_step(state);
```

Em `advance_conjugation`, substituir:

```rust
            let flexao = &state.flexoes[state.index];
            state.steno = TextInput::new(flexao.steno.clone());
            state.translation =
                TextInput::new(flexao.words.first().cloned().unwrap_or_default());
            false
```

por:

```rust
            load_step(state);
            false
```

Em `activate_review`, substituir o `match flexoes.first().cloned()` inteiro:

```rust
                        match flexoes.first().cloned() {
                            Some(first) => AppFlow::ConjugatingVerb(ConjugationState {
                                steno: TextInput::new(first.steno),
                                translation: TextInput::new(
                                    first.words.first().cloned().unwrap_or_default(),
                                ),
                                flexoes,
                                index: 0,
                                decided: Vec::new(),
                                focused: AddField::default(),
                                raiz_word: word,
                                raiz_steno: steno,
                            }),
                            None => AppFlow::AddingEntry(AddEntryState {
                                steno: TextInput::new(steno),
                                translation: TextInput::new(word),
                                category,
                                ..Default::default()
                            }),
                        }
```

por:

```rust
                        if flexoes.is_empty() {
                            AppFlow::AddingEntry(AddEntryState {
                                steno: TextInput::new(steno),
                                translation: TextInput::new(word),
                                category,
                                ..Default::default()
                            })
                        } else {
                            let mut state = ConjugationState {
                                flexoes,
                                raiz_word: word,
                                raiz_steno: steno,
                                ..Default::default()
                            };
                            load_step(&mut state);
                            AppFlow::ConjugatingVerb(state)
                        }
```

- [ ] **Step 5: Ensinar `move_suggestion` a navegar na esteira**

Em `stenust/src/app/update.rs`, substituir `fn move_suggestion` inteira por:

```rust
fn move_suggestion(model: &mut Model, delta: isize) {
    match &mut model.flow {
        AppFlow::SuggestingPlural(state) => match state.focused {
            AddField::Steno => {
                let len = state.steno_candidates.len();
                if len == 0 {
                    return;
                }
                state.steno_index =
                    ((state.steno_index as isize + delta).rem_euclid(len as isize)) as usize;
                state.steno = TextInput::new(state.steno_candidates[state.steno_index].clone());
            }
            AddField::Translation => {
                let len = state.word_candidates.len();
                if len == 0 {
                    return;
                }
                state.word_index =
                    ((state.word_index as isize + delta).rem_euclid(len as isize)) as usize;
                state.translation = TextInput::new(state.word_candidates[state.word_index].clone());
            }
        },
        AppFlow::ConjugatingVerb(state) => {
            let len = state.word_candidates.len();
            if state.focused != AddField::Translation || len == 0 {
                return;
            }
            state.word_index =
                ((state.word_index as isize + delta).rem_euclid(len as isize)) as usize;
            state.translation = TextInput::new(state.word_candidates[state.word_index].clone());
        }
        _ => {}
    }
    recompute_conflicts(model);
}
```

O `return` cedo pula o `recompute_conflicts`, exatamente como o código atual do plural já faz quando não há candidata.

- [ ] **Step 6: Rodar os testes de transição**

Run: `cargo test --test tea_transitions`
Expected: PASS, incluindo os quatro testes novos.

- [ ] **Step 7: Escrever o teste de teclado**

Acrescentar ao fim de `stenust/tests/input_mapping.rs`:

```rust
#[test]
fn ctrl_up_and_down_walk_the_candidates_in_the_conjugation_esteira() {
    let model = Model {
        flow: AppFlow::ConjugatingVerb(ConjugationState::default()),
        ..Model::default()
    };

    assert_eq!(
        map_key(&model, ctrl(KeyCode::Down)),
        Some(Message::NextSuggestion)
    );
    assert_eq!(
        map_key(&model, ctrl(KeyCode::Up)),
        Some(Message::PreviousSuggestion)
    );
}
```

`ConjugationState` já está importado no arquivo (linha 390 usa `ConjugationState::default()`); se o import estiver com caminho completo ali, use a mesma forma.

- [ ] **Step 8: Rodar e ver falhar**

Run: `cargo test --test input_mapping ctrl_up_and_down_walk_the_candidates_in_the_conjugation_esteira`
Expected: FAIL com `assertion failed: left == right`, esquerda `None`.

- [ ] **Step 9: Mapear as teclas**

Em `stenust/src/app/input.rs`, substituir o bloco de Ctrl de `map_conjugation_key` (linhas 92 a 98):

```rust
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipConjugacao),
            KeyCode::Left => Some(Message::PreviousConjugacao),
            _ => None,
        };
    }
```

por:

```rust
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipConjugacao),
            KeyCode::Left => Some(Message::PreviousConjugacao),
            KeyCode::Down => Some(Message::NextSuggestion),
            KeyCode::Up => Some(Message::PreviousSuggestion),
            _ => None,
        };
    }
```

- [ ] **Step 10: Rodar a suíte inteira**

Run: `cargo test`
Expected: PASS.

- [ ] **Step 11: Lint, format e commit**

```bash
cargo fmt
cargo clippy
git add stenust/src/app/model.rs stenust/src/app/update.rs stenust/src/app/input.rs stenust/tests/tea_transitions.rs stenust/tests/input_mapping.rs
git commit -m "feat(conjugation): navigate word candidates inside the esteira"
```

---

### Task 5: Coluna de sugestões na tela da esteira

**Files:**
- Modify: `stenust/src/ui/screens/conjugation_step.rs`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `ConjugationState.word_candidates`, `ConjugationState.word_index` (Task 4); `SuggestionColumn::new(candidates: &[String], selected: Option<usize>, focused: bool, theme: &Theme)`.
- Produces: nada consumido por tarefas seguintes.

- [ ] **Step 1: Escrever os testes de tela**

Acrescentar ao fim de `stenust/tests/ui_widgets.rs`:

```rust
fn conjugation_screen_rows(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::conjugation_step::render(model, &theme, f))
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

fn conjugation_model(words: &[&str]) -> Model {
    let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    Model {
        flow: AppFlow::ConjugatingVerb(stenust::app::model::ConjugationState {
            flexoes: vec![stenust::domain::conjugation::Flexao {
                slot: "gerundio".to_string(),
                words: words.clone(),
                steno: "-R/*D".to_string(),
            }],
            index: 0,
            decided: Vec::new(),
            steno: AppTextInput::new("-R/*D"),
            translation: AppTextInput::new(words[0].clone()),
            word_candidates: words,
            word_index: 0,
            focused: AddField::Translation,
            raiz_word: "reclamo".to_string(),
            raiz_steno: "-R".to_string(),
        }),
        ..Model::default()
    }
}

#[test]
fn conjugation_screen_lists_the_gerundio_candidates() {
    let model = conjugation_model(&["reclamando", "reclamendo", "reclamindo"]);
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("reclamendo"), "screen = {screen:?}");
    assert!(screen.contains("reclamindo"), "screen = {screen:?}");
    assert!(screen.contains("Sugestões: Ctrl+↑/↓"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_hides_the_column_for_a_single_candidate() {
    let model = conjugation_model(&["reclamo"]);
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("reclamo"), "screen = {screen:?}");
    assert!(!screen.contains("Sugestões"), "screen = {screen:?}");
    assert!(screen.contains("Campo: <Tab>"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_hint_fits_80_columns_when_there_are_candidates() {
    let model = conjugation_model(&["reclamando", "reclamendo", "reclamindo"]);
    let rows = conjugation_screen_rows(&model, 80, 24);

    assert_eq!(
        &rows[23],
        "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestões: Ctrl+↑/↓ Abortar: <Esc>",
        "hint must render intact at 80 columns, not truncated: rows = {rows:?}"
    );
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test ui_widgets conjugation_screen`
Expected: FAIL. `conjugation_screen_lists_the_gerundio_candidates` não acha `reclamendo` nem o texto de sugestões; `conjugation_screen_hint_fits_80_columns_when_there_are_candidates` acha o hint antigo.

- [ ] **Step 3: Renderizar a coluna e trocar o hint**

Em `stenust/src/ui/screens/conjugation_step.rs`, acrescentar aos imports:

```rust
use crate::ui::widgets::suggestion_column::SuggestionColumn;
```

Substituir a constante `HINT` por duas:

```rust
const HINT: &str = "Aceitar: <Enter>  Pular: Ctrl+→  Voltar: Ctrl+←  Campo: <Tab>  Abortar: <Esc>";
const HINT_COM_CANDIDATAS: &str =
    "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestões: Ctrl+↑/↓ Abortar: <Esc>";
```

No destructuring do `Layout::vertical`, renomear o slot `_spacer` para `columns_area` (a posição na lista não muda, segue `Constraint::Min(0)`).

Depois do bloco que renderiza o label da flexão e antes do bloco do conflito, acrescentar:

```rust
    if state.word_candidates.len() > 1 {
        let [_steno_column, word_column] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(columns_area);
        let selected = state
            .word_candidates
            .iter()
            .position(|candidate| candidate == state.translation.value());
        frame.render_widget(
            SuggestionColumn::new(
                &state.word_candidates,
                selected,
                state.focused == AddField::Translation,
                theme,
            ),
            word_column,
        );
    }
```

Substituir a linha do hint:

```rust
    frame.render_widget(Paragraph::new(Line::styled(HINT, theme.link)), hint_area);
```

por:

```rust
    let hint = if state.word_candidates.len() > 1 {
        HINT_COM_CANDIDATAS
    } else {
        HINT
    };
    frame.render_widget(Paragraph::new(Line::styled(hint, theme.link)), hint_area);
```

O hint com candidatas ocupa exatamente 80 colunas, os mesmos do passo de plural, e por isso abre mão de anunciar o `<Tab>`, igual ao plural faz hoje.

- [ ] **Step 4: Rodar os testes de tela**

Run: `cargo test --test ui_widgets conjugation_screen`
Expected: PASS nos três.

- [ ] **Step 5: Rodar a suíte inteira**

Run: `cargo test`
Expected: PASS.

- [ ] **Step 6: Lint, format e commit**

```bash
cargo fmt
cargo clippy
git add stenust/src/ui/screens/conjugation_step.rs stenust/tests/ui_widgets.rs
git commit -m "feat(ui): show the gerundio candidates column in the esteira"
```

---

## Verificação final

Depois da Task 5, rodar de dentro de `stenust/`:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

E um teste manual no app real: adicionar o verbo `reclamo` / `-R` como verbo, confirmar que o passo 4 mostra `reclamando` com as três candidatas e que Ctrl+↓ com foco na palavra troca para `reclamendo`, e que o passo 12 sugere `reclamam` / `-R/A*BG`.
