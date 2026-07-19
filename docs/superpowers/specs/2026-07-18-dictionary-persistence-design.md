# Spec: Persistencia do dicionario com efeitos explicitos

**Data:** 2026-07-18
**Branch de trabalho:** `feat/dictionary-persistence` (merge em `develop`)
**Arquitetura de referencia:** `docs/architecture.md` (secao 6, Efeitos e persistencia)
**Requisitos:** RF-05 (iteracao sobre dicionarios pre-existentes), RNF-03 (escrita transacional), RF-01.6 (varredura de conflito no dicionario real)

---

## 1. Objetivo

Hoje o app sobe com `Model::default()`: dicionario vazio, nunca le disco, nunca
escreve. Tudo que o usuario adiciona evapora ao sair, e a deteccao de conflito roda
contra um dicionario vazio, o que a torna decorativa.

Esta fatia liga o app ao disco: carrega um dicionario Plover real no boot e persiste
cada entrada confirmada com escrita transacional. Para isso, introduz `Effect`, o
mecanismo que mantem o `update` puro enquanto o I/O acontece fora dele.

E a fatia que desbloqueia as demais: busca (RF-03) precisa de dicionario carregado,
resolucao de conflito (RF-02.3) precisa da linha do arquivo real, e o wizard de
flexoes gera entradas em massa que sem persistencia se perdem.

## 2. Escopo

Dentro:
- `Effect` e mudanca de assinatura do `update` para `(Model, Option<Effect>)`.
- `Dictionary`: `from_json`, `to_json`, `load`, `save`, `save_to`, `open`.
- Escrita atomica (temp no mesmo diretorio + rename).
- Modulo `config`: leitura do TOML e resolucao do dicionario ativo.
- Argumento de CLI posicional para o caminho do dicionario.
- Rodape exibindo o dicionario ativo e a contagem de entradas.
- Testes: `dictionary_io`, `config` (nova suite), `tea_transitions`, `ui_widgets`.

Fora (fatias futuras):
- Seletor de arquivo dentro da TUI (abrir/trocar dicionario sem reiniciar).
- Flags de CLI alem do argumento posicional (`--init`, `--dict`).
- Tabela de flexoes verbais no TOML (RF-06). O arquivo de config nasce aqui, mas so
  com a chave `dictionary`; a secao `[flexoes]` entra com o engine de conjugacao.
- Multiplos dicionarios ativos ao mesmo tempo.

## 3. Efeitos

`update` permanece puro: nao le nem escreve arquivo. Escrita em disco vira dado.

```rust
// src/app/effect.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    SaveDictionary,
}
```

```rust
pub fn update(model: Model, message: Message) -> (Model, Option<Effect>)
```

`Effect` e um marcador, nao carrega dados. O `bin` le `model.dictionary`, que ja
guarda seu proprio `path`. A alternativa (`SaveDictionary(Dictionary)`) seria
auto-contida, mas clonaria o dicionario inteiro a cada entrada confirmada sem
ganho pratico.

`Option` em vez de `Vec`: nenhuma mensagem precisa de dois efeitos. Vira `Vec`
depois, se precisar.

**Quem emite:** apenas `ConfirmEntry`, e apenas no ramo sem conflito. Conflito
detectado bloqueia a insercao e devolve `None`. Todas as demais mensagens devolvem
`None`.

Loop no `bin`:

```rust
let (next, effect) = update(model, message);
model = next;
if let Some(Effect::SaveDictionary) = effect {
    model.dictionary.save()?;
}
```

O `?` propaga para `run`, que retorna ao `main` depois de `ratatui::restore()`. O
terminal precisa estar restaurado antes de a mensagem de erro imprimir, senao ela
sai embaralhada no buffer alternativo.

## 4. I/O do dicionario

### `from_json`

Parse via `serde_json::Map<String, Value>`, que preserva a ordem original das
entradas gracas a feature `preserve_order` ja habilitada no `Cargo.toml`. Valor
que nao seja string produz `Err`, nunca `panic`.

### `to_json`

Serializacao manual no formato Plover: uma entrada por linha, chaves sem
indentacao.

```
{
"S": "sim",
"KAT": "gato"
}
```

`serde_json::to_string_pretty` nao serve: indenta, e o teste proibe (`!json.contains("  \"")`).
Chave e valor passam por `serde_json::to_string` individualmente para escapar
corretamente. Concatenar aspas a mao quebraria com as traducoes reais, que contem
`{^H}`, acentos e chaves.

### `save_to` (RNF-03)

Escrita atomica com `tempfile::NamedTempFile::new_in(parent)` seguido de
`.persist(path)`.

`new_in` no diretorio de destino e obrigatorio, nao preferencia: `persist` nao
move arquivos entre filesystems, e o rename so e atomico dentro do mesmo. Falha no
meio da escrita deixa o JSON intacto e o `Drop` do `NamedTempFile` limpa o temporario
sozinho. `persist` sobrescreve destino existente nos tres sistemas operacionais.

Isso promove `tempfile` de dev-dependency para dependency. Ja esta no lockfile.

### `open`

```rust
pub fn open(path: &Path) -> Result<Self>
```

Arquivo existe: carrega. Nao existe: dicionario vazio com o `path` ja armado.
Sem ela, um dicionario novo nasceria sem `path` e o primeiro `save()` nao teria
onde escrever.

`save()` sem `path` devolve `Err`, nunca `panic`. Como o boot sempre passa por
`open`, isso so alcanca um `Dictionary` construido em memoria (`new`/`from_pairs`),
caso dos testes.

## 5. Configuracao e boot

### Arquivo de config

```rust
// src/config.rs
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub dictionary: String,
}
```

```rust
impl Config {
    pub fn path() -> Option<PathBuf>            // <config>/stenust/config.toml
    pub fn parse(toml: &str) -> Result<Self>    // puro, sem disco
    pub fn load_from(path: &Path) -> Result<Self>
    pub fn load() -> Result<Self>               // Self::path() + load_from
}
```

`parse` e `load_from` existem para o teste: a suite exercita `parse` com TOML
literal e `load_from` com um `tempdir`, nunca `load`, que resolveria o diretorio de
config real do usuario.

`config.rs` fica na raiz da lib, nao em `domain`: configuracao e wiring da
aplicacao, nao regra de estenotipia. Nao depende de `domain`, `app` nem `ui`.

Local, via crate `dirs`:

```
dirs::config_dir().join("stenust").join("config.toml")

  Linux:   ~/.config/stenust/config.toml
  Windows: %APPDATA%\stenust\config.toml
  macOS:   ~/Library/Application Support/stenust/config.toml
```

Usamos `dirs` e nao `directories`: `ProjectDirs::from` exige qualifier e organizacao
e insere um segmento extra no Windows (`...\stenust\config\config.toml`).

TOML e nao JSON porque o arquivo e editado a mao e vai hospedar a tabela de flexoes
da RF-06, que precisa de comentarios explicando cada slot.

Config ausente nao e erro: vira `Default`. O arquivo nao e criado no boot; abrir o
programa nao deve escrever em disco por conta propria.

### Resolucao do dicionario ativo

```rust
pub fn resolve_dictionary_path(arg: Option<String>, config: &Config) -> Option<PathBuf>
```

Funcao pura na lib, chamada pelo `bin`. Precedencia:

```
1. argumento de CLI          -> usa
2. config.dictionary != ""   -> usa
3. nenhum                    -> None
```

String vazia no TOML equivale a ausente. `~` inicial e expandido, ja que o usuario
vai escrever `~/plover/main.json` e o TOML nao expande sozinho.

CLI e `std::env::args().nth(1)`, sem `clap`: um argumento posicional nao justifica a
dependencia. Entra quando aparecerem flags.

Manter a resolucao como funcao pura na lib (em vez de logica solta no `bin`) e o que
torna a precedencia testavel sem mexer em `argv` real nem no disco.

### Mensagem do caso sem dicionario

Impressa em stderr antes de `ratatui::init()`. A TUI nunca abre. Precisa ensinar as
duas saidas e mostrar o path de config realmente resolvido:

```
stenust: nenhum dicionario definido.

  informe o caminho como argumento:
      stenust /caminho/dicionario.json

  ou defina em C:\Users\gabri\AppData\Roaming\stenust\config.toml:
      dictionary = "C:/caminho/dicionario.json"
```

## 6. Tratamento de erro

| Situacao | Quando | Resultado |
|---|---|---|
| Sem path (CLI e config vazios) | boot | stderr + exit 1, TUI nao abre |
| TOML invalido | boot | stderr + exit 1 |
| JSON do dicionario invalido | boot | stderr + exit 1 |
| Arquivo de dicionario nao existe | boot | dicionario vazio com path armado |
| `save` falha | runtime | `restore()`, stderr, exit 1 |

**TOML invalido e erro, nao fallback silencioso:** ignorar a config faria o app abrir
um dicionario diferente do que o usuario configurou, sem aviso.

**JSON invalido e erro critico:** tratar um dicionario ilegivel como vazio e depois
salvar por cima destruiria o dicionario do usuario. Nunca abrir em cima de um arquivo
que nao conseguimos parsear.

**Falha ao salvar e fatal.** Como salvamos apos cada `ConfirmEntry`, o disco ja esta
atualizado ate a entrada anterior: a perda se limita a entrada corrente. Nao ha
estado sujo nem divergencia entre memoria e disco para o usuario raciocinar.

## 7. Superficie visivel

Aceitar "arquivo inexistente vira dicionario vazio" cria um risco: um typo no path
(`nvo.json` em vez de `novo.json`) abre um dicionario vazio silenciosamente, com
cara de funcionamento normal.

Mitigacao: o rodape passa a exibir, alinhado a esquerda, o dicionario ativo e a
contagem de entradas. O lado direito segue com a mensagem de star, o link e a versao.

```
~/plover/main.json (4213 entradas)          deixe uma star ... Gabriel-c0Nsp  v0.1.0
```

Um dicionario que deveria ter milhares de entradas aparecendo com `(0 entradas)` e
o sinal de que o path esta errado.

## 8. Estrategia de testes (TDD)

Ordem vermelho -> verde por suite.

| Suite | Testes |
|---|---|
| `dictionary_io` | 5 ja existentes e RED (parse preservando ordem, formato Plover, round-trip, save/load, sem sobra de temporario) mais: `open` em path inexistente, JSON invalido devolve `Err`, valor nao-string devolve `Err` |
| `config` (nova) | `dictionary` vazio resolve para `None`, expansao de `~`, arquivo ausente vira `Default`, TOML invalido devolve `Err`, precedencia CLI sobre config |
| `tea_transitions` | 22 existentes adaptadas ao novo retorno; novas: `ConfirmEntry` sem conflito emite `Some(SaveDictionary)`, com conflito emite `None`, demais mensagens emitem `None` |
| `ui_widgets` | rodape renderiza path e contagem de entradas |

**Adaptacao das 22 existentes:** a mudanca de assinatura quebra toda chamada a
`update`. Helper local na suite mantem o diff em uma palavra por chamada:

```rust
fn apply(model: Model, message: Message) -> Model {
    update(model, message).0
}
```

Os testes de efeito assertam a tupla diretamente, sem o helper.

**Isolamento:** nenhum teste toca o diretorio de config real do usuario. `Config`
e lida a partir de um path injetado e os testes de dicionario usam `tempfile::tempdir()`.

## 9. Dependencias novas

| Crate | Finalidade |
|---|---|
| `toml` | Parse do arquivo de configuracao |
| `dirs` | Diretorio de config padrao por sistema operacional |
| `tempfile` | Escrita atomica (promovido de dev-dependency) |

## 10. Impacto no codigo existente

| Arquivo | Mudanca |
|---|---|
| `src/app/update.rs` | Assinatura e todos os ramos passam a devolver tupla |
| `src/app/effect.rs` | Novo |
| `src/app/mod.rs` | Exporta `effect` |
| `src/config.rs` | Novo |
| `src/lib.rs` | Exporta `config` |
| `src/domain/dictionary.rs` | Implementa os cinco `todo!()` e adiciona `open` |
| `src/main.rs` | Resolucao de path e boot, execucao de efeito no loop |
| `src/ui/widgets/footer.rs` | Recebe path e contagem |
| `stenust/Cargo.toml` | Tres dependencias |
