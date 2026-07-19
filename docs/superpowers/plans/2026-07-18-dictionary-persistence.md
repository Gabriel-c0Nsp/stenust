# Dictionary Persistence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ligar o Stenust ao disco: carregar um dicionario Plover real no boot e persistir cada entrada confirmada com escrita transacional, sem quebrar a pureza do `update`.

**Architecture:** `update` passa a devolver `(Model, Option<Effect>)`. `Effect` e um enum de dados que descreve I/O sem executa-lo; o `bin` e o unico executor. `Dictionary` ganha serializacao Plover e escrita atomica (temp no mesmo diretorio + rename). Um modulo `config` novo resolve qual dicionario abrir, com precedencia argumento de CLI sobre arquivo TOML.

**Tech Stack:** Rust 2024, ratatui 0.30, crossterm 0.29, serde_json (`preserve_order`), color-eyre, `toml`, `dirs`, `tempfile`.

**Spec de referencia:** `docs/superpowers/specs/2026-07-18-dictionary-persistence-design.md`
**Arquitetura:** `docs/architecture.md` secao 6

## Global Constraints

- Todos os comandos rodam de `stenust/` (diretorio do pacote Cargo).
- **Sem em dashes** em codigo, comentario ou mensagem de commit. Use hifen ou virgula.
- **Evite comentarios.** Nomes claros e funcoes com uma responsabilidade. Comente so logica genuinamente obscura.
- Commits seguem Conventional Commits (`feat`, `fix`, `docs`, `test`, `refactor`, `chore`). O hook `cc-hook` rejeita o que fugir do formato.
- **Nunca faca `git add`** de `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/` ou qualquer arquivo de tooling de assistente.
- **Nunca commite `docs/example_dict.json`.** E um dicionario Plover real, ja no `.gitignore`.
- Nao credite assistente em commit, PR ou documentacao.
- Suites RED por design, **nao** rode `cargo test` sem alvo: `conjugation`, `pluralization`, `search`, `steno_representation`. Sempre use `--test <nome>` explicito.
- `cargo clippy --all-targets -- -D warnings` precisa sair limpo ao fim de cada task.
- Rode `cargo fmt` antes de cada commit. O codigo deste plano nao esta garantidamente canonico para o rustfmt.

---

### Task 1: Serializacao JSON do dicionario

Implementa `from_json` e `to_json`. Puro, sem tocar disco. Fecha 3 dos 5 testes RED de `dictionary_io`.

**Files:**
- Modify: `stenust/src/domain/dictionary.rs:67-72`
- Test: `stenust/tests/dictionary_io.rs` (ja existe, RED)

**Interfaces:**
- Consumes: `Entry { steno: String, translation: String }` de `domain::entry`; `Dictionary::insert`, `Dictionary::entries`, `Dictionary::new`.
- Produces:
  - `Dictionary::from_json(json: &str) -> color_eyre::Result<Dictionary>`
  - `Dictionary::to_json(&self) -> String`

- [ ] **Step 1: Rodar os testes existentes para confirmar que falham**

Run: `cargo test --test dictionary_io 2>&1 | tail -20`

Expected: FAIL. Os testes entram em `panic` com a mensagem dos `todo!()`, algo como `not yet implemented: RF-05: parse a Plover JSON dictionary preserving entry order`.

- [ ] **Step 2: Adicionar o teste de valor nao-string**

Adicione ao final de `stenust/tests/dictionary_io.rs`:

```rust
#[test]
fn rejects_entries_whose_value_is_not_a_string() {
    let json = "{\n\"S\": 42\n}";

    let result = Dictionary::from_json(json);

    assert!(
        result.is_err(),
        "a non-string value must be an error, not a silent entry"
    );
}

#[test]
fn rejects_malformed_json() {
    let json = "{\n\"S\": \"sim\"";

    let result = Dictionary::from_json(json);

    assert!(result.is_err(), "truncated JSON must be an error");
}
```

- [ ] **Step 3: Rodar para confirmar que os dois novos tambem falham**

Run: `cargo test --test dictionary_io rejects 2>&1 | tail -20`

Expected: FAIL com `not yet implemented: RF-05: parse a Plover JSON dictionary preserving entry order`.

- [ ] **Step 4: Implementar `from_json` e `to_json`**

Em `stenust/src/domain/dictionary.rs`, troque o import do topo:

```rust
use crate::domain::entry::Entry;
use color_eyre::Result;
use color_eyre::eyre::eyre;
use std::path::{Path, PathBuf};
```

Substitua os metodos `from_json` e `to_json` (as duas assinaturas com `todo!()`) por:

```rust
    pub fn from_json(json: &str) -> Result<Self> {
        let parsed: serde_json::Map<String, serde_json::Value> = serde_json::from_str(json)?;
        let mut dictionary = Self::new();
        for (steno, value) in parsed {
            let translation = value
                .as_str()
                .ok_or_else(|| eyre!("a entrada \"{steno}\" nao mapeia para uma string"))?;
            dictionary.entries.push(Entry::new(steno, translation));
        }
        Ok(dictionary)
    }

    pub fn to_json(&self) -> String {
        let mut json = String::from("{\n");
        let last = self.entries.len().saturating_sub(1);
        for (index, entry) in self.entries.iter().enumerate() {
            json.push_str(&quote(&entry.steno));
            json.push_str(": ");
            json.push_str(&quote(&entry.translation));
            if index < last {
                json.push(',');
            }
            json.push('\n');
        }
        json.push_str("}\n");
        json
    }
```

Adicione, no fim do arquivo e fora do `impl Dictionary`:

```rust
fn quote(value: &str) -> String {
    serde_json::Value::String(value.to_string()).to_string()
}
```

`quote` existe porque as traducoes reais contem `{^H}`, acentos e chaves. Concatenar aspas a mao produziria JSON invalido. `serde_json::to_string_pretty` tambem nao serve: indenta, e o formato Plover exige chave sem indentacao.

- [ ] **Step 5: Rodar a suite e confirmar que passa**

Run: `cargo test --test dictionary_io 2>&1 | tail -20`

Expected: os 5 testes de serializacao passam (`parses_plover_json_preserving_entry_order`, `serializes_to_plover_format_one_entry_per_line`, `round_trips_a_dictionary_through_json`, `rejects_entries_whose_value_is_not_a_string`, `rejects_malformed_json`). Os 2 de disco (`atomic_save_persists_and_reloads_from_disk`, `atomic_save_leaves_no_temporary_files_behind`) ainda falham com `not yet implemented: RNF-03`. Isso e esperado, a Task 2 fecha.

- [ ] **Step 6: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add src/domain/dictionary.rs tests/dictionary_io.rs
git commit -m "feat(domain): serialize and parse Plover JSON dictionaries"
```

---

### Task 2: Persistencia atomica em disco

Implementa `load`, `save`, `save_to` e a nova `open`. Fecha os 2 testes RED restantes de `dictionary_io`.

**Files:**
- Modify: `stenust/src/domain/dictionary.rs` (metodos `load`, `save`, `save_to`; adiciona `open`)
- Modify: `stenust/Cargo.toml` (promove `tempfile`)
- Test: `stenust/tests/dictionary_io.rs`

**Interfaces:**
- Consumes: `Dictionary::from_json`, `Dictionary::to_json` (Task 1).
- Produces:
  - `Dictionary::load(path: &Path) -> Result<Dictionary>` (define `self.path`)
  - `Dictionary::open(path: &Path) -> Result<Dictionary>` (arquivo ausente vira vazio com `path` armado)
  - `Dictionary::save(&self) -> Result<()>`
  - `Dictionary::save_to(&self, path: &Path) -> Result<()>`

- [ ] **Step 1: Promover `tempfile` a dependencia**

Em `stenust/Cargo.toml`, mova `tempfile` de `[dev-dependencies]` para `[dependencies]`. A secao `[dev-dependencies]` fica vazia e deve ser removida:

```toml
[dependencies]
ratatui = "0.30.0"
serde = { version = "1.0.219", features = ["derive"] }
serde_json = { version = "1.0.140", features = ["preserve_order"] }
color-eyre = "0.6.5"
crossterm = "0.29.0"
tempfile = "3"
```

Nao duplique a entrada nas duas secoes. Dependencias normais ja ficam disponiveis para os testes de integracao; repetir em `[dev-dependencies]` seria redundante.

- [ ] **Step 2: Escrever os testes novos**

Adicione ao final de `stenust/tests/dictionary_io.rs`:

```rust
#[test]
fn open_creates_an_empty_dictionary_when_the_file_is_missing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("ainda-nao-existe.json");

    let dictionary = Dictionary::open(&path).expect("a missing path should open empty");

    assert!(dictionary.is_empty());
    assert_eq!(dictionary.path(), Some(path.as_path()));
    assert!(!path.exists(), "open must not create the file");
}

#[test]
fn open_loads_an_existing_dictionary() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    Dictionary::from_pairs([("S", "sim")])
        .save_to(&path)
        .expect("save");

    let dictionary = Dictionary::open(&path).expect("an existing file should load");

    assert_eq!(dictionary.get("S"), Some("sim"));
    assert_eq!(dictionary.path(), Some(path.as_path()));
}

#[test]
fn save_reuses_the_path_captured_on_open() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    let mut dictionary = Dictionary::open(&path).expect("open");
    dictionary.insert("KAT", "gato");

    dictionary.save().expect("save should reuse the path from open");

    let reloaded = Dictionary::load(&path).expect("load");
    assert_eq!(reloaded.get("KAT"), Some("gato"));
}

#[test]
fn save_without_a_path_is_an_error() {
    let dictionary = Dictionary::from_pairs([("S", "sim")]);

    let result = dictionary.save();

    assert!(result.is_err(), "a dictionary without a path has nowhere to write");
}
```

- [ ] **Step 3: Rodar para confirmar que falham**

Run: `cargo test --test dictionary_io 2>&1 | tail -30`

Expected: FAIL. Os testes de `open` nao compilam ainda (`no function or associated item named 'open' found`) e os de save entram no `todo!()` do `save_to`.

- [ ] **Step 4: Implementar os quatro metodos**

Em `stenust/src/domain/dictionary.rs`, adicione ao topo:

```rust
use std::io::Write;
use tempfile::NamedTempFile;
```

Substitua `load`, `save` e `save_to` (as tres assinaturas com `todo!()`) por:

```rust
    pub fn load(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let mut dictionary = Self::from_json(&json)?;
        dictionary.path = Some(path.to_path_buf());
        Ok(dictionary)
    }

    pub fn open(path: &Path) -> Result<Self> {
        if path.exists() {
            return Self::load(path);
        }
        Ok(Self {
            entries: Vec::new(),
            path: Some(path.to_path_buf()),
        })
    }

    pub fn save(&self) -> Result<()> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| eyre!("dicionario sem caminho definido"))?;
        self.save_to(path)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let parent = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        std::fs::create_dir_all(parent)?;

        let mut file = NamedTempFile::new_in(parent)?;
        file.write_all(self.to_json().as_bytes())?;
        file.flush()?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    }
```

Tres pontos que nao sao preferencia e sim requisito:

1. `NamedTempFile::new_in(parent)`, nunca o temp do sistema. `persist` nao move arquivo entre filesystems, e o rename so e atomico dentro do mesmo. Alem disso o teste `atomic_save_leaves_no_temporary_files_behind` inspeciona o diretorio de destino.
2. `map_err(|error| error.error)` extrai o `io::Error` de dentro do `PersistError`, que carrega o arquivo junto e nao converte direto para `eyre::Report`.
3. Falha no meio da escrita deixa o JSON de destino intacto, e o `Drop` do `NamedTempFile` remove o temporario sozinho.

- [ ] **Step 5: Rodar a suite inteira e confirmar verde**

Run: `cargo test --test dictionary_io 2>&1 | tail -20`

Expected: PASS, `test result: ok. 11 passed; 0 failed`.

- [ ] **Step 6: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add Cargo.toml Cargo.lock src/domain/dictionary.rs tests/dictionary_io.rs
git commit -m "feat(domain): persist dictionaries with atomic writes"
```

---

### Task 3: Modulo de configuracao e resolucao do dicionario

Cria `config.rs` e a funcao pura que decide qual dicionario abrir.

**Files:**
- Create: `stenust/src/config.rs`
- Modify: `stenust/src/lib.rs`
- Modify: `stenust/Cargo.toml`
- Test: `stenust/tests/config.rs` (nova)

**Interfaces:**
- Consumes: nada de `domain`, `app` ou `ui`. `config` e wiring, nao regra de estenotipia.
- Produces:
  - `Config { pub dictionary: String }` com `Default`, `Deserialize`, `Debug`, `Clone`, `PartialEq`, `Eq`
  - `Config::path() -> Option<PathBuf>`
  - `Config::parse(toml: &str) -> Result<Config>`
  - `Config::load_from(path: &Path) -> Result<Config>`
  - `Config::load() -> Result<Config>`
  - `resolve_dictionary_path(arg: Option<String>, config: &Config) -> Option<PathBuf>`

- [ ] **Step 1: Adicionar as dependencias**

Em `stenust/Cargo.toml`, secao `[dependencies]`, adicione:

```toml
toml = "0.8"
dirs = "5"
```

Usamos `dirs` e nao `directories`: `ProjectDirs::from` exige qualifier e organizacao e insere um segmento extra no Windows (`...\stenust\config\config.toml`).

- [ ] **Step 2: Escrever a suite de testes**

Crie `stenust/tests/config.rs`:

```rust
use stenust::config::{Config, resolve_dictionary_path};

#[test]
fn parses_a_configured_dictionary_path() {
    let config = Config::parse("dictionary = \"/tmp/main.json\"").expect("valid TOML should parse");

    assert_eq!(config.dictionary, "/tmp/main.json");
}

#[test]
fn defaults_to_an_empty_dictionary_when_the_key_is_absent() {
    let config = Config::parse("").expect("empty TOML is valid");

    assert_eq!(config, Config::default());
}

#[test]
fn rejects_malformed_toml() {
    let result = Config::parse("dictionary = ");

    assert!(result.is_err(), "malformed TOML must not silently become Default");
}

#[test]
fn missing_config_file_becomes_default() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");

    let config = Config::load_from(&path).expect("a missing config file is not an error");

    assert_eq!(config, Config::default());
}

#[test]
fn loads_config_from_disk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "dictionary = \"/tmp/main.json\"").expect("write");

    let config = Config::load_from(&path).expect("load");

    assert_eq!(config.dictionary, "/tmp/main.json");
}

#[test]
fn empty_configured_dictionary_resolves_to_none() {
    let config = Config::default();

    assert_eq!(resolve_dictionary_path(None, &config), None);
}

#[test]
fn resolves_the_configured_dictionary_when_there_is_no_argument() {
    let config = Config {
        dictionary: "/tmp/main.json".to_string(),
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    assert!(resolved.ends_with("main.json"));
}

#[test]
fn command_line_argument_wins_over_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
    };

    let resolved =
        resolve_dictionary_path(Some("/tmp/argumento.json".to_string()), &config).expect("path");

    assert!(resolved.ends_with("argumento.json"));
}

#[test]
fn blank_argument_falls_back_to_config() {
    let config = Config {
        dictionary: "/tmp/config.json".to_string(),
    };

    let resolved = resolve_dictionary_path(Some("   ".to_string()), &config).expect("path");

    assert!(resolved.ends_with("config.json"));
}

#[test]
fn expands_a_leading_tilde_in_the_configured_path() {
    let config = Config {
        dictionary: "~/plover/main.json".to_string(),
    };

    let resolved = resolve_dictionary_path(None, &config).expect("path");

    let home = dirs::home_dir().expect("home dir");
    assert!(resolved.starts_with(&home), "expected under {home:?}: {resolved:?}");
    assert!(resolved.ends_with("plover/main.json"));
}
```

Nenhum teste chama `Config::load()`: ela resolveria o diretorio de config real do usuario. A suite exercita apenas `parse` e `load_from`, ambos isolados.

`dirs` e `tempfile` ja sao dependencias normais do pacote (Step 1 desta task e Task 2), entao o teste as usa sem nenhuma entrada adicional no `Cargo.toml`.

- [ ] **Step 3: Rodar para confirmar que falha**

Run: `cargo test --test config 2>&1 | tail -20`

Expected: FAIL na compilacao, `unresolved import stenust::config` / `could not find config in stenust`.

- [ ] **Step 4: Implementar o modulo**

Crie `stenust/src/config.rs`:

```rust
use color_eyre::Result;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub dictionary: String,
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("stenust").join("config.toml"))
    }

    pub fn parse(toml: &str) -> Result<Self> {
        Ok(toml::from_str(toml)?)
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        Self::parse(&std::fs::read_to_string(path)?)
    }

    pub fn load() -> Result<Self> {
        match Self::path() {
            Some(path) => Self::load_from(&path),
            None => Ok(Self::default()),
        }
    }
}

pub fn resolve_dictionary_path(arg: Option<String>, config: &Config) -> Option<PathBuf> {
    let raw = arg
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .or_else(|| {
            let configured = config.dictionary.trim();
            (!configured.is_empty()).then(|| configured.to_string())
        })?;

    Some(expand_home(&raw))
}

fn expand_home(raw: &str) -> PathBuf {
    let Some(rest) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) else {
        return PathBuf::from(raw);
    };

    match dirs::home_dir() {
        Some(home) => home.join(rest),
        None => PathBuf::from(raw),
    }
}
```

Em `stenust/src/lib.rs`, adicione o modulo mantendo a ordem alfabetica:

```rust
pub mod app;
pub mod config;
pub mod domain;
pub mod ui;
```

- [ ] **Step 5: Rodar e confirmar verde**

Run: `cargo test --test config 2>&1 | tail -20`

Expected: PASS, `test result: ok. 10 passed; 0 failed`.

- [ ] **Step 6: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add Cargo.toml Cargo.lock src/config.rs src/lib.rs tests/config.rs
git commit -m "feat(config): resolve active dictionary from CLI and TOML config"
```

---

### Task 4: `Effect` e mudanca de assinatura do `update`

O coracao da fatia. `update` passa a devolver `(Model, Option<Effect>)` e as 45 chamadas da suite existente sao adaptadas.

**Files:**
- Create: `stenust/src/app/effect.rs`
- Modify: `stenust/src/app/mod.rs`
- Modify: `stenust/src/app/update.rs:10` (assinatura) e `:93-112` (`ConfirmEntry`)
- Modify: `stenust/tests/tea_transitions.rs`
- Modify: `stenust/src/main.rs:24` (call site, mantem compilando)

**Interfaces:**
- Consumes: `Model`, `Message`, `detect_conflict`, `Dictionary::insert`.
- Produces:
  - `Effect::SaveDictionary` (enum `stenust::app::effect::Effect`, deriva `Debug, Clone, PartialEq, Eq`)
  - `update(model: Model, message: Message) -> (Model, Option<Effect>)`

- [ ] **Step 1: Criar o enum `Effect`**

Crie `stenust/src/app/effect.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    SaveDictionary,
}
```

Em `stenust/src/app/mod.rs`, adicione o modulo mantendo a ordem alfabetica:

```rust
pub mod effect;
pub mod input;
pub mod message;
pub mod model;
pub mod text_input;
pub mod update;
```

- [ ] **Step 2: Adaptar as chamadas existentes na suite de transicoes**

As 45 chamadas atuais sao todas planas (`let model = update(...)`), nenhuma aninhada. Troque todas de uma vez por um helper e depois volte atras nos testes de efeito.

Run:

```bash
sed -i 's/\bupdate(/apply(/g' tests/tea_transitions.rs
```

Depois adicione o helper logo abaixo dos `use` no topo de `stenust/tests/tea_transitions.rs`:

```rust
fn apply(model: Model, message: Message) -> Model {
    update(model, message).0
}
```

O `sed` tambem renomeou o `use ... update` do topo. Verifique a linha de import e garanta que ela continua importando `update`, nao `apply`:

Run: `grep -n "^use\|fn apply" tests/tea_transitions.rs | head -12`

Expected: uma linha `use stenust::app::update::update;` (ou equivalente com `{...}`) intacta, seguida do `fn apply`. Se o `sed` tiver alterado o import para `apply`, corrija de volta para `update` manualmente.

- [ ] **Step 3: Escrever os testes de efeito**

Adicione ao final de `stenust/tests/tea_transitions.rs`:

```rust
#[test]
fn confirming_a_clean_entry_requests_a_save() {
    let mut model = Model::default();
    model.flow = AppFlow::AddingEntry(AddEntryState {
        steno: TextInput::new("KAT"),
        translation: TextInput::new("gato"),
        ..Default::default()
    });

    let (model, effect) = update(model, Message::ConfirmEntry);

    assert_eq!(effect, Some(Effect::SaveDictionary));
    assert_eq!(model.dictionary.get("KAT"), Some("gato"));
}

#[test]
fn confirming_a_conflicting_entry_requests_no_save() {
    let mut model = Model::default();
    model.dictionary.insert("KAT", "gata");
    model.flow = AppFlow::AddingEntry(AddEntryState {
        steno: TextInput::new("KAT"),
        translation: TextInput::new("gato"),
        ..Default::default()
    });

    let (model, effect) = update(model, Message::ConfirmEntry);

    assert_eq!(effect, None, "a conflict blocks the insert, so there is nothing to save");
    assert_eq!(model.dictionary.get("KAT"), Some("gata"));
}

#[test]
fn navigation_messages_request_no_effect() {
    let (_, effect) = update(Model::default(), Message::MenuDown);

    assert_eq!(effect, None);
}
```

Ajuste os `use` do topo do arquivo para incluir o que os testes novos precisam:

```rust
use stenust::app::effect::Effect;
use stenust::app::model::{AddEntryState, AppFlow, Model};
use stenust::app::text_input::TextInput;
```

Mantenha os imports que ja existiam. Se algum destes ja estiver no arquivo, nao duplique.

- [ ] **Step 4: Rodar para confirmar que falha**

Run: `cargo test --test tea_transitions 2>&1 | tail -20`

Expected: FAIL na compilacao. `mismatched types: expected Model, found (Model, Option<Effect>)` no helper `apply`, ou `this function takes 2 arguments` conforme a ordem de resolucao.

- [ ] **Step 5: Mudar a assinatura do `update`**

Em `stenust/src/app/update.rs`, adicione o import:

```rust
use crate::app::effect::Effect;
```

Troque a assinatura e o inicio do corpo:

```rust
pub fn update(mut model: Model, message: Message) -> (Model, Option<Effect>) {
    let mut effect = None;
    match message {
```

Substitua o bloco inteiro do `Message::ConfirmEntry` por:

```rust
        Message::ConfirmEntry => {
            let pair = if let AppFlow::AddingEntry(ref state) = model.flow {
                Some((
                    state.steno.value().to_string(),
                    state.translation.value().to_string(),
                ))
            } else {
                None
            };
            if let Some((steno, translation)) = pair {
                match detect_conflict(&model.dictionary, &steno, &translation) {
                    Some(conflict) => model.conflicts = vec![conflict],
                    None => {
                        model.conflicts.clear();
                        model.dictionary.insert(steno, translation);
                        model.flow = AppFlow::AddMenu { selection: 0 };
                        effect = Some(Effect::SaveDictionary);
                    }
                }
            }
        }
```

Troque a linha final da funcao, de `model` para:

```rust
    (model, effect)
}
```

Nao mexa nos demais bracos do `match`. Todos continuam sem emitir efeito, e `effect` permanece `None` para eles.

- [ ] **Step 6: Manter o `main.rs` compilando**

Em `stenust/src/main.rs:24`, troque:

```rust
            model = update(model, message);
```

por:

```rust
            let (next, _effect) = update(model, message);
            model = next;
```

O efeito passa a ser executado de verdade na Task 6. Aqui so mantemos a arvore compilando.

- [ ] **Step 7: Rodar e confirmar verde**

Run: `cargo test --test tea_transitions 2>&1 | tail -20`

Expected: PASS, `test result: ok. 25 passed; 0 failed` (22 adaptadas mais 3 novas).

- [ ] **Step 8: Confirmar que nada mais quebrou**

Run: `cargo test --test conflict_detection --test input_mapping --test text_input --test ui_widgets 2>&1 | grep "test result"`

Expected: quatro linhas `test result: ok`, com 5, 6, 7 e 12 testes.

- [ ] **Step 9: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add src/app/effect.rs src/app/mod.rs src/app/update.rs src/main.rs tests/tea_transitions.rs
git commit -m "feat(app): return explicit effects from the update reducer"
```

---

### Task 5: Rodape mostra o dicionario ativo

Mitigacao do risco aceito no design: path digitado errado abre um dicionario vazio silenciosamente. O rodape torna isso visivel.

**Files:**
- Modify: `stenust/src/ui/widgets/footer.rs`
- Modify: `stenust/src/ui/screens/main_menu.rs:35`
- Modify: `stenust/src/ui/screens/add_menu.rs:40`
- Test: `stenust/tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `Theme`, `Model::dictionary`, `Dictionary::path`, `Dictionary::len`.
- Produces: `Footer::new(theme: &Theme, dictionary_path: Option<&Path>, entry_count: usize) -> Footer`

- [ ] **Step 1: Escrever os testes**

Adicione ao final de `stenust/tests/ui_widgets.rs`:

```rust
#[test]
fn footer_shows_the_active_dictionary_and_entry_count() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");
    let path = std::path::PathBuf::from("/tmp/main.json");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, Some(path.as_path()), 4213), area);
        })
        .expect("draw");

    let dump = terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect::<String>();
    assert!(dump.contains("main.json"), "footer is missing the active dictionary: {dump}");
    assert!(dump.contains("4213 entradas"), "footer is missing the entry count: {dump}");
    assert!(dump.contains("Gabriel-c0Nsp"), "footer lost its right-hand side: {dump}");
}

#[test]
fn footer_without_a_dictionary_shows_only_the_right_side() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, None, 0), area);
        })
        .expect("draw");

    let dump = terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect::<String>();
    assert!(dump.contains("Gabriel-c0Nsp"));
    assert!(!dump.contains("entradas"), "no dictionary means no count: {dump}");
}

#[test]
fn footer_uses_the_singular_for_a_single_entry() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");
    let path = std::path::PathBuf::from("/tmp/main.json");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, Some(path.as_path()), 1), area);
        })
        .expect("draw");

    let dump = terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect::<String>();
    assert!(dump.contains("1 entrada"), "expected the singular form: {dump}");
    assert!(!dump.contains("1 entradas"), "unexpected plural: {dump}");
}
```

A suite nao tem helper compartilhado de dump; cada teste monta o seu. Os tres acima seguem esse padrao.

- [ ] **Step 2: Atualizar o teste de rodape ja existente**

`stenust/tests/ui_widgets.rs:113` chama a assinatura antiga e quebraria a compilacao. Troque:

```rust
            f.render_widget(Footer::new(&theme), area);
```

por:

```rust
            f.render_widget(Footer::new(&theme, None, 0), area);
```

O teste `footer_shows_star_message_user_and_version` segue valendo: sem dicionario ativo, o rodape mostra so o lado direito.

- [ ] **Step 3: Rodar para confirmar que falha**

Run: `cargo test --test ui_widgets footer 2>&1 | tail -20`

Expected: FAIL na compilacao, `this function takes 1 argument but 3 arguments were supplied`.

- [ ] **Step 4: Implementar o rodape**

Substitua o conteudo de `stenust/src/ui/widgets/footer.rs` por:

```rust
use std::path::Path;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct Footer<'a> {
    theme: &'a Theme,
    dictionary_path: Option<&'a Path>,
    entry_count: usize,
}

impl<'a> Footer<'a> {
    pub fn new(theme: &'a Theme, dictionary_path: Option<&'a Path>, entry_count: usize) -> Self {
        Self {
            theme,
            dictionary_path,
            entry_count,
        }
    }

    fn active_dictionary(&self) -> Option<String> {
        let path = self.dictionary_path?;
        let noun = if self.entry_count == 1 {
            "entrada"
        } else {
            "entradas"
        };
        Some(format!(
            "{} ({} {noun})",
            path.display(),
            self.entry_count
        ))
    }
}

impl Widget for Footer<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let version = env!("CARGO_PKG_VERSION");
        let credits = Line::from(vec![
            Span::styled("considere deixar uma estrela :)   ", self.theme.footer),
            Span::styled("Gabriel-c0Nsp", self.theme.link),
            Span::styled(format!("   v{version}"), self.theme.footer),
        ])
        .right_aligned();

        Paragraph::new(credits).render(area, buf);

        if let Some(active) = self.active_dictionary() {
            let line = Line::from(Span::styled(active, self.theme.description));
            Paragraph::new(line).render(area, buf);
        }
    }
}
```

O lado direito e desenhado primeiro e o esquerdo por cima, ambos na mesma `area`. Em terminal estreito com path longo, o path vence, que e o comportamento util: e a informacao que denuncia o dicionario errado.

- [ ] **Step 5: Atualizar os dois call sites**

Em `stenust/src/ui/screens/main_menu.rs:35`, troque:

```rust
    frame.render_widget(Footer::new(theme), footer_area);
```

por:

```rust
    frame.render_widget(
        Footer::new(theme, model.dictionary.path(), model.dictionary.len()),
        footer_area,
    );
```

Em `stenust/src/ui/screens/add_menu.rs:40`, aplique exatamente a mesma troca. Ambas as funcoes `render` ja recebem `model: &Model`.

- [ ] **Step 6: Rodar e confirmar verde**

Run: `cargo test --test ui_widgets 2>&1 | tail -20`

Expected: PASS, `test result: ok. 15 passed; 0 failed` (12 anteriores mais 3 novas).

O teste antigo `main_menu_screen_shows_title_menu_and_footer` continua passando: ele so procura `Gabriel-c0Nsp`, que segue no lado direito.

- [ ] **Step 7: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add src/ui/widgets/footer.rs src/ui/screens/main_menu.rs src/ui/screens/add_menu.rs tests/ui_widgets.rs
git commit -m "feat(ui): show active dictionary and entry count in the footer"
```

---

### Task 6: Boot, resolucao do dicionario e execucao de efeitos

Amarra tudo: le config, resolve o path, abre o dicionario, executa `Effect::SaveDictionary` no loop.

**Files:**
- Modify: `stenust/src/main.rs` (arquivo inteiro)

**Interfaces:**
- Consumes: `Config::load`, `resolve_dictionary_path`, `Config::path` (Task 3); `Dictionary::open`, `Dictionary::save` (Task 2); `update` com tupla e `Effect::SaveDictionary` (Task 4).
- Produces: binario que abre um dicionario real e persiste cada entrada confirmada.

- [ ] **Step 1: Reescrever `main.rs`**

Substitua o conteudo de `stenust/src/main.rs` por:

```rust
use std::path::PathBuf;
use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use stenust::app::effect::Effect;
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use stenust::config::{Config, resolve_dictionary_path};
use stenust::domain::dictionary::Dictionary;
use stenust::ui::view::view;

fn main() -> Result<()> {
    color_eyre::install()?;

    let config = Config::load()?;
    let Some(path) = resolve_dictionary_path(std::env::args().nth(1), &config) else {
        eprintln!("{}", missing_dictionary_message());
        std::process::exit(1);
    };

    let model = Model {
        dictionary: Dictionary::open(&path)?,
        ..Default::default()
    };

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, model);
    ratatui::restore();
    result
}

fn missing_dictionary_message() -> String {
    let config_path = Config::path()
        .unwrap_or_else(|| PathBuf::from("config.toml"))
        .display()
        .to_string();

    format!(
        "stenust: nenhum dicionario definido.\n\
         \n\
         \x20 informe o caminho como argumento:\n\
         \x20     stenust /caminho/dicionario.json\n\
         \n\
         \x20 ou defina em {config_path}:\n\
         \x20     dictionary = \"/caminho/dicionario.json\""
    )
}

fn run(terminal: &mut DefaultTerminal, mut model: Model) -> Result<()> {
    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;

        if let Some(message) = poll_message(&model)? {
            let (next, effect) = update(model, message);
            model = next;
            if let Some(effect) = effect {
                perform(&effect, &model)?;
            }
        }
    }
    Ok(())
}

fn perform(effect: &Effect, model: &Model) -> Result<()> {
    match effect {
        Effect::SaveDictionary => model.dictionary.save(),
    }
}

fn poll_message(model: &Model) -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))?
        && let Event::Key(key) = event::read()?
    {
        return Ok(map_key(model, key));
    }
    Ok(None)
}
```

Tres pontos deliberados:

1. `Config::load()?` e `Dictionary::open(&path)?` rodam **antes** de `ratatui::init()`. TOML invalido ou JSON invalido abortam sem nunca entrar no buffer alternativo do terminal.
2. `run` devolve o erro para o `main`, que so o propaga **depois** de `ratatui::restore()`. Sem isso a mensagem de erro sairia embaralhada na tela alternativa.
3. `perform` recebe `&Model` em vez de o `Effect` carregar o dicionario. Evita clonar milhares de entradas a cada entrada confirmada.

`PathBuf` e o unico tipo de `std::path` importado: ele aparece no fallback de `missing_dictionary_message`. Nao importe `Path`, o clippy com `-D warnings` reprova import nao usado.

- [ ] **Step 2: Verificar que compila**

Run: `cargo build 2>&1 | tail -20`

Expected: `Finished dev profile`, sem warning.

- [ ] **Step 3: Verificar o caminho sem dicionario**

Run: `cargo run 2>&1 | tail -12`

Expected: a TUI nao abre. Saida contendo `stenust: nenhum dicionario definido.`, as duas instrucoes, e o path real do config (no Windows, algo sob `AppData\Roaming\stenust\config.toml`). Exit code 1.

- [ ] **Step 4: Verificar o ciclo completo com um dicionario de verdade**

```bash
mkdir -p ../target-scratch
printf '{\n"S": "sim"\n}\n' > ../target-scratch/teste.json
cargo run -- ../target-scratch/teste.json
```

Na TUI: `adicionar` -> `substantivo` -> digite `KAT`, Tab, `gato`, Enter, depois `q` para sair.

Run: `cat ../target-scratch/teste.json`

Expected:

```
{
"S": "sim",
"KAT": "gato"
}
```

O rodape, durante a sessao, deve mostrar `../target-scratch/teste.json (1 entrada)` no inicio e `(2 entradas)` apos a insercao.

Limpe depois: `rm -rf ../target-scratch`

- [ ] **Step 5: Verificar que o arquivo inexistente vira dicionario novo**

```bash
cargo run -- ../target-scratch/novo.json
```

Expected: a TUI abre com o rodape mostrando `(0 entradas)`. Adicione uma entrada e saia; o arquivo passa a existir com ela dentro. Limpe depois com `rm -rf ../target-scratch`.

- [ ] **Step 6: Formatar, lintar e commitar**

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
git add src/main.rs
git commit -m "feat: load the active dictionary at boot and persist confirmed entries"
```

---

### Task 7: Verificacao final e atualizacao da arquitetura

**Files:**
- Modify: `docs/architecture.md` (se houver drift)
- Test: todas as suites em escopo

**Interfaces:**
- Consumes: tudo das Tasks 1 a 6.
- Produces: branch pronta para merge em `develop`.

- [ ] **Step 1: Rodar todas as suites em escopo**

Run:

```bash
cargo test --test conflict_detection --test config --test dictionary_io --test input_mapping --test tea_transitions --test text_input --test ui_widgets 2>&1 | grep "test result"
```

Expected: sete linhas `test result: ok`, somando 81 testes (5 + 10 + 12 + 7 + 25 + 7 + 15).

Nao rode `cargo test` sem alvo. `conjugation`, `pluralization`, `search` e `steno_representation` continuam RED por design.

- [ ] **Step 2: Confirmar fmt e clippy limpos**

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

Expected: ambos com exit 0 e sem saida de diagnostico.

- [ ] **Step 3: Conferir a arquitetura contra o codigo entregue**

Leia `docs/architecture.md` secoes 2, 3 e 6 e compare com o que foi implementado. Verifique especificamente:

- A secao 2 lista as camadas; `config` e um modulo novo na raiz da lib e precisa aparecer.
- A secao 6 descreve `Effect` e a escrita atomica. Confirme que a assinatura documentada bate com a real (`(Model, Option<Effect>)`) e que os nomes de variante conferem (`SaveDictionary`).
- A secao 6 menciona realimentar o loop com uma `Message` de resultado. **Isso nao foi implementado**: falha ao salvar e fatal, conforme decidido no spec. Corrija o texto para descrever o comportamento real.

Aplique as correcoes necessarias. Se a secao ja estiver fiel, nao invente mudanca.

- [ ] **Step 4: Commitar a atualizacao de docs, se houver**

```bash
git add docs/architecture.md
git commit -m "docs: align architecture with implemented persistence layer"
```

Se o Step 3 nao encontrou drift, pule este step e registre no relatorio que a arquitetura ja estava fiel.

- [ ] **Step 5: Confirmar que nenhum arquivo indevido foi commitado**

Run: `git diff --stat develop..HEAD`

Expected: apenas arquivos sob `stenust/src/`, `stenust/tests/`, `stenust/Cargo.toml`, `stenust/Cargo.lock` e `docs/`. Nenhuma ocorrencia de `CLAUDE.md`, `.claude/`, `.idea/`, `.zed/`, `docs/example_dict.json` ou arquivos de scratch.

---

## Notas de execucao

**Suites RED por design.** `conjugation`, `pluralization`, `search` e `steno_representation` contem specs de TDD para engines ainda nao implementados. Elas devem continuar falhando ao fim deste plano. Verificacao sempre com `--test <nome>` explicito.

**Contagens esperadas por suite ao fim:**

| Suite | Antes | Depois |
|---|---|---|
| `conflict_detection` | 5 | 5 |
| `config` | nao existe | 10 |
| `dictionary_io` | 0 de 5 (RED) | 12 |
| `input_mapping` | 7 | 7 |
| `tea_transitions` | 22 | 25 |
| `text_input` | 7 | 7 |
| `ui_widgets` | 12 | 15 |
