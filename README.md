# Stenust

[![CI](https://github.com/Gabriel-c0Nsp/stenust/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/Gabriel-c0Nsp/stenust/actions/workflows/ci.yml?query=branch%3Adevelop)

Stenust é uma ferramenta de terminal (TUI) escrita em Rust para construir e manter dicionários de estenotipia em português.

A ferramenta guia a inserção de cada palavra. Ela sugere flexões verbais, feminino e plural, detecta conflitos com o dicionário enquanto você digita e grava o conjunto inteiro de uma vez, no formato JSON usado pelo [Plover](https://www.openstenoproject.org/plover/).

## Funcionalidades

- Inserção guiada de substantivos, com sugestão de feminino e de plural.
- Inserção guiada de verbos, com uma etapa para cada flexão configurada, seguida da substantivação e plural.
- Detecção de conflitos em tempo real, contra o dicionário e contra as entradas que ainda não foram gravadas.
- Revisão do lote antes de gravar e gravação atômica do arquivo.
- Busca por esteno ou por palavra, com o esteno exibido na forma canônica ou na forma reduzida.
- Tabela de flexões verbais configurável em TOML.

## Pré-requisitos

- Rust 1.88 ou mais recente. Este projeto usa a edição 2024.
- Um terminal com suporte a cores RGB (true color).

## Instalação

### Pelo crates.io

```bash
cargo install stenust
```

O Cargo instala o binário `stenust` em `~/.cargo/bin` (no Windows, `%USERPROFILE%\.cargo\bin`). O `rustup` já coloca essa pasta no `PATH`. Para atualizar, rode o mesmo comando de novo.

### Direto do GitHub

Instala a versão mais recente da branch `main`, que pode estar à frente da última versão publicada:

```bash
cargo install --git https://github.com/Gabriel-c0Nsp/stenust
```

### A partir do código-fonte

O crate fica no subdiretório `stenust/` do repositório.

```bash
git clone https://github.com/Gabriel-c0Nsp/stenust.git
cd stenust/stenust
cargo install --path .
```

Para compilar sem instalar, rode `cargo build --release` no mesmo diretório. O binário fica em `stenust/target/release/stenust` (`stenust.exe` no Windows).

## Uso

```bash
stenust [caminho/dicionario.json]
```

### Qual dicionário é aberto

O Stenust procura o dicionário nesta ordem:

1. O caminho passado como argumento.
2. A chave `dictionary` do arquivo de configuração (veja [Configuração](#configuração)).

Se nenhum dos dois estiver definido, o programa encerra antes de abrir a interface e mostra como definir o caminho.

OBS: Um caminho para um arquivo que não existe é válido: o Stenust começa um dicionário vazio e cria o arquivo, e as pastas que faltarem, na primeira gravação. Por isso um caminho digitado errado também abre um dicionário vazio. O rodapé mostra o dicionário ativo e o número de entradas. Confira o rodapé ao iniciar.

### Menu principal

| Opção | O que faz |
|---|---|
| adicionar | Abre o menu de categorias: verbo ou substantivo. |
| buscar | Abre a busca no dicionário. |
| sair | Encerra o programa. |

### Adicionar um substantivo

1. Em **adicionar**, escolha **substantivo**.
2. Digite o esteno e a palavra (ex.: `KAT` e `gato`). Confirme com `Enter`.
3. **Feminino.** Quando a palavra não termina em "a", o Stenust sugere o feminino e o esteno com asterisco (ex.: `KA*T` e `gata`). Aceite, edite ou pule a etapa.
4. **Plural.** O Stenust sugere o plural da palavra e do esteno (ex.: `KATS` e `gatos`). Se você aceitou o feminino, a etapa seguinte sugere o plural do feminino.
5. **Revisão.** A tela lista as entradas do lote. Escolha **salvar**, **voltar a editar** ou **cancelar**.

### Adicionar um verbo

1. Em **adicionar**, escolha **verbo**.
2. Digite o esteno e a palavra da primeira pessoa do presente (ex.: `SABG` e `examino`). Essa forma é a raiz de onde saem as demais.
3. **Flexões.** O Stenust percorre as flexões configuradas, uma por etapa, com a palavra e o esteno já sugeridos. Com a tabela padrão, o infinitivo sugere `SABG/AR` e `examinar`. O topo da tela mostra o nome da flexão e a posição (ex.: `Flexão 3/15: infinitivo`).
4. **Substantivação.** O campo da palavra começa vazio, porque a forma substantivada não segue uma regra previsível. O esteno sugerido é a raiz com `-S` final (ex.: `SABGS`). Digite a palavra (ex.: `exame`). Se você pular essa etapa, o verbo termina sem a etapa de plural.
5. **Plural da substantivação.** O Stenust sugere o esteno com `-SZ` final e o plural da palavra (ex.: `SABGSZ` e `exames`).
6. **Revisão**, igual à dos substantivos.

### Atalhos

**Menus** (principal, adicionar e revisão)

| Tecla | Ação |
|---|---|
| `↑` / `↓` ou `k` / `j` | Move a seleção |
| `Enter` | Escolhe a opção |
| `Esc` | No menu principal, sai. No menu adicionar, volta ao menu principal. Na revisão, cancela o lote |
| `q` | Sai do programa (menu principal e menu adicionar) |
| `PgUp` / `PgDn` | Rola a lista de entradas (revisão) |

**Campos de esteno e palavra** (entrada inicial e etapas)

| Tecla | Ação |
|---|---|
| `Tab` | Alterna entre o campo do esteno e o da palavra |
| `←` / `→`, `Home` / `End` | Move o cursor |
| `Backspace` / `Delete` | Apaga caracteres |
| `Enter` | Confirma a entrada ou aceita a etapa |
| `Ctrl+→` | Pula a etapa atual |
| `Ctrl+←` | Nas etapas de verbo, volta à etapa anterior. No feminino e no plural, volta à entrada inicial |
| `Ctrl+↑` / `Ctrl+↓` | Percorre as sugestões, quando há mais de uma (ex.: gerúndio em -ando, -endo ou -indo) |
| `Esc` | Abandona o lote e volta ao menu adicionar |

**Busca**

| Tecla | Ação |
|---|---|
| Qualquer texto | Filtra as entradas |
| `↑` / `↓`, `PgUp` / `PgDn` | Rola os resultados |
| `Tab` | Alterna entre a forma canônica e a reduzida |
| `Esc` | Volta ao menu principal |

No macOS, o sistema usa `Ctrl+←` e `Ctrl+→` para trocar de mesa (Mission Control). Para pular e voltar etapas no Stenust, desative esses atalhos em Ajustes do Sistema > Teclado > Atalhos de Teclado > Mission Control.

## Configuração

### Onde fica o arquivo

| Sistema | Caminho |
|---|---|
| Linux | `$XDG_CONFIG_HOME/stenust/config.toml`, ou `~/.config/stenust/config.toml` quando `XDG_CONFIG_HOME` não está definida |
| macOS | `~/Library/Application Support/stenust/config.toml` |
| Windows | `%APPDATA%\stenust\config.toml` (ex.: `C:\Users\<usuário>\AppData\Roaming\stenust\config.toml`) |

O arquivo é opcional, e o Stenust não o cria. Para usá-lo, crie a pasta `stenust` e o arquivo `config.toml` nesse caminho. Sem o arquivo, valem os valores padrão descritos abaixo.

O arquivo [`stenust/config.example.toml`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/stenust/config.example.toml) traz um exemplo completo, com a tabela padrão de flexões.

### Chaves

| Chave | Tipo | Padrão | Descrição |
|---|---|---|---|
| `dictionary` | texto | nenhum | Caminho do dicionário. Aceita `~/` para a pasta do usuário. O argumento da linha de comando tem precedência sobre esta chave. |
| `busca_forma_reduzida` | booleano | `false` | `true` abre a busca na forma reduzida. `Tab` alterna a forma durante a execução, sem gravar a escolha no arquivo. |
| `[[conjugacao.flexao]]` | lista de tabelas | tabela padrão | Flexões sugeridas no fluxo de verbos. Veja a seção seguinte. |

Exemplo mínimo:

```toml
dictionary = "~/dicionario.json"
busca_forma_reduzida = false
```

### Flexões verbais

Cada bloco `[[conjugacao.flexao]]` define uma etapa do fluxo de verbos. As etapas aparecem na ordem do arquivo.

| Campo | Obrigatório | Descrição |
|---|---|---|
| `nome` | sim | Identificador da flexão. Aparece no topo da etapa e precisa ser único. |
| `palavra` | sim | Modelo da palavra. Aceita um texto ou uma lista de textos. Uma lista vira sugestões alternativas, que `Ctrl+↑` e `Ctrl+↓` percorrem. |
| `esteno` | sim | Modelo do esteno. |
| `habilitado` | não | `false` desativa a flexão sem apagá-la. O padrão é `true`. |

Como os modelos funcionam:

- `{raiz}` é substituído pela raiz digitada na entrada inicial, isto é, a palavra ou o esteno da primeira pessoa do presente.
- Em `palavra`, cada `^` dentro das chaves remove um caractere do fim da raiz. Com a raiz `examino`, `{^raiz}ar` gera `examinar` e `{^raiz}ei` gera `examinei`.
- Em `esteno`, a barra `/` separa os toques. Um `*` no início do modelo acrescenta o asterisco ao toque da raiz: com a raiz `SABG`, `*{raiz}` gera `SA*BG`.

```toml
[[conjugacao.flexao]]
nome = "infinitivo"
palavra = "{^raiz}ar"
esteno = "{raiz}/AR"

[[conjugacao.flexao]]
nome = "gerundio"
palavra = ["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"]
esteno = "{raiz}/*D"
```

Regras importantes:

- Sem nenhum bloco `[[conjugacao.flexao]]`, vale a tabela padrão, com 13 flexões da primeira conjugação (verbos em -ar). É a mesma tabela do arquivo de exemplo.
- Com pelo menos um bloco, a configuração substitui a tabela padrão inteira. Liste todas as flexões que você quer usar.
- O Stenust valida a tabela ao iniciar. Um `nome` repetido, ou um modelo sem `{raiz}`, encerra o programa com uma mensagem que aponta a flexão com problema.

## Formato do dicionário

O dicionário é um objeto JSON no formato do Plover, que mapeia cada esteno para uma palavra:

```json
{
"KAT": "gato",
"KATS": "gatos",
"SABG/AR": "examinar"
}
```

- A barra `/` separa os toques de um esteno com mais de um toque.
- O Stenust preserva a ordem das entradas e acrescenta as novas no fim.
- A gravação usa uma entrada por linha, para manter o diff limpo em dicionários versionados.
- A gravação é atômica: o Stenust escreve um arquivo temporário na mesma pasta e depois o renomeia sobre o dicionário. Uma interrupção no meio da gravação não corrompe o arquivo.
- Todo valor precisa ser um texto. Um valor de outro tipo impede a abertura do dicionário.

## Status dos requisitos

O documento completo está em [`docs/requisitos.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/requisitos.md). Dos 36 requisitos, 28 estão concluídos, 5 estão parciais e 3 estão pendentes.

| Grupo | Total | Concluídos | Parciais | Pendentes |
|---|---|---|---|---|
| RF-01 Adição de entrada | 15 | 13 | 2 | 0 |
| RF-02 Resolução de conflitos | 7 | 2 | 3 | 2 |
| RF-03 Busca | 2 | 2 | 0 | 0 |
| RF-04 Representação de estenos | 4 | 4 | 0 | 0 |
| RF-05 Dicionários pré-existentes | 1 | 0 | 0 | 1 |
| RF-06 Flexões configuráveis | 3 | 3 | 0 | 0 |
| RNF Não funcionais | 4 | 4 | 0 | 0 |
| **Total** | **36** | **28** | **5** | **3** |

| Requisito | Resumo | Status |
|---|---|---|
| RF-01.1 | Campo de texto para o esteno, com edição semelhante à de editores de linha de comando | Concluído |
| RF-01.2 | Categorização da palavra (verbo, substantivo, adjetivo etc.) | Parcial: o menu oferece só verbo e substantivo |
| RF-01.3 | Fluxo de etapas para as flexões verbais | Concluído |
| RF-01.4 | Sugestão de plural para todos os tipos de palavra | Parcial: substantivos e substantivação. Depende das categorias de RF-01.2 |
| RF-01.5 | Palavra e esteno sugeridos em cada flexão | Concluído |
| RF-01.6 | Varredura de conflitos a cada inserção, incluindo as flexões | Concluído |
| RF-01.7 | Edição da palavra e do esteno sugeridos antes de confirmar | Concluído |
| RF-01.8 | Pular etapas individualmente | Concluído |
| RF-01.9 | Etapa de substantivação no fim do fluxo de verbos | Concluído |
| RF-01.10 | Substantivação pode ser pulada | Concluído |
| RF-01.11 | Palavra substantivada começa vazia | Concluído |
| RF-01.12 | Esteno da substantivação sugerido com `-S` final | Concluído |
| RF-01.13 | Plural da palavra substantivada | Concluído |
| RF-01.14 | Plural da substantivação sugerido com `-SZ` | Concluído |
| RF-01.15 | Detecção de conflitos na substantivação e no seu plural | Concluído |
| RF-02.1 | Interface clara para resolver conflitos | Parcial: há o aviso, mas não uma tela de resolução |
| RF-02.2 | Aviso visual de conflito | Concluído |
| RF-02.3 | Linha do conflito no arquivo JSON | Parcial: a linha é calculada, mas não aparece na tela |
| RF-02.4 | Alterar a entrada base e reiniciar o fluxo | Parcial: disponível no feminino e no plural, não nas etapas de verbo |
| RF-02.5 | Corrigir pontualmente a entrada em conflito | Concluído |
| RF-02.6 | Abrir o dicionário no `$EDITOR` (Unix) ou instruir a edição manual (Windows) | Pendente |
| RF-02.7 | Resolução recursiva de conflitos | Pendente |
| RF-03.1 | Busca pelo esteno | Concluído |
| RF-03.2 | Busca pela palavra | Concluído |
| RF-04.1 | Busca exibe o esteno na forma canônica ou na reduzida, uma por vez | Concluído |
| RF-04.3 | Forma padrão definida na configuração | Concluído |
| RF-04.4 | Seletor de forma na busca, válido só na execução corrente | Concluído |
| RF-04.5 | Dicionário sempre na forma canônica | Concluído |
| RF-05.1 | Aplicar o fluxo de adição a entradas de dicionários já existentes | Pendente |
| RF-06.1 | Alterar os padrões de flexão sem mudar o código | Concluído |
| RF-06.2 | Padrões de flexão em um único ponto configurável | Concluído |
| RF-06.3 | Validação dos padrões de flexão | Concluído |
| RNF-01 | Verificação de conflitos reativa, a cada tecla | Concluído |
| RNF-02 | Busca atualizada conforme a digitação | Concluído |
| RNF-03 | Inserção transacional no dicionário | Concluído |
| RNF-04 | Motor de flexão parametrizável | Concluído |

## Desenvolvimento

Rode os comandos a partir do diretório `stenust/`:

```bash
cargo run -- caminho/dicionario.json   # executa em modo debug
cargo test                             # roda a suíte de testes
cargo clippy --all-targets             # lint
cargo fmt                              # formatação
```

A arquitetura segue The Elm Architecture (TEA), modelada como uma máquina de estados finita. Documentação complementar:

- [`docs/requisitos.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/requisitos.md): requisitos funcionais e não funcionais.
- [`docs/architecture.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/architecture.md): camadas, fluxo de dados e estratégia de testes.
- [`docs/layout_estenografia_brasileira.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/layout_estenografia_brasileira.md): layout do teclado estenográfico.
- [`docs/flexoes_verbais.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/flexoes_verbais.md): conjugação de referência do verbo reclamar.
- [`docs/anotacoes.md`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/docs/anotacoes.md): anotações de estudo da apostila.

### Publicação de versões

Cada versão publicada no crates.io tem uma tag `vX.Y.Z` correspondente no GitHub. Para lançar uma versão:

1. Atualize `version` em `stenust/Cargo.toml`, rode `cargo check` para atualizar o `Cargo.lock` e faça o commit.
2. Integre na `main` e crie a tag com a mesma versão: `git tag v0.2.0`.
3. Envie a tag: `git push origin v0.2.0`.

O workflow `release.yml` confere se a tag bate com a versão do `Cargo.toml`, roda os testes, publica no crates.io via Trusted Publishing e cria a release no GitHub com notas geradas a partir dos commits.

## Licença

Distribuído sob a licença MIT. Veja [`LICENSE`](https://github.com/Gabriel-c0Nsp/stenust/blob/main/LICENSE).
