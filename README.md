# Stenust

[![CI](https://github.com/Gabriel-c0Nsp/stenust/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/Gabriel-c0Nsp/stenust/actions/workflows/ci.yml?query=branch%3Adevelop)

> 🚧 **Em desenvolvimento ativo** — não pronto para uso em produção.

Ferramenta TUI (interface textual) em Rust para construção e gerenciamento de dicionários estenográficos em português, no formato JSON. O nome combina *Steno* + *Rust*.

## Status

Projeto em fase inicial de implementação. A arquitetura segue **The Elm Architecture (TEA)** modelada como uma máquina de estados finita (FSM). APIs, formato de dicionário e fluxos de interação ainda podem mudar.

## Stack

- **Rust 2024**
- **Ratatui** — renderização da TUI
- **crossterm** — backend de terminal
- **serde_json** — leitura/escrita do dicionário
- **color-eyre** — tratamento de erros

## Build & Run

Os comandos são executados a partir do diretório `stenust/`:

```bash
cargo run              # executa em modo debug
cargo build --release  # build de produção
cargo test             # roda a suíte de testes
cargo clippy           # lint
cargo fmt              # formatação
```

As suítes ainda não implementadas ficam marcadas com `#[ignore]`, citando o requisito
que as desbloqueia. Para ver o que falta na fase RED do TDD:

```bash
cargo test --no-fail-fast -- --ignored
```

## Documentação

O documento de requisitos completo está em [`docs/requisitos.md`](docs/requisitos.md).

## Licença

Ver [`LICENSE`](LICENSE).
