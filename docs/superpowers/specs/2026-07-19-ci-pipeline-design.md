# Spec: Pipeline de CI no GitHub Actions

**Data:** 2026-07-19
**Branch de trabalho:** `ci/github-actions` (merge em `develop`)
**Arquitetura de referencia:** `docs/architecture.md`
**Requisitos:** nenhum RF/RNF direto. Infraestrutura de suporte ao fluxo de desenvolvimento.

---

## 1. Objetivo

O repositorio nao tem CI. Hoje a unica forma de saber se o projeto esta saudavel e
clonar, lembrar de rodar `cargo fmt --check`, `cargo clippy` e a lista correta de
suites de teste, e comparar o resultado com o que se esperava. Nada disso e visivel
para quem apenas abre o repositorio.

O objetivo e um sinal verde ou vermelho confiavel, visivel no topo do README, que
cubra formatacao, lint e testes em Linux e Windows.

## 2. O problema central: as suites RED

Quatro suites falham **por design**, nao por regressao. Elas foram escritas na fase
RED do TDD e chamam funcoes que ainda sao `todo!()`:

| Suite | Testes | Requisitos |
|-------|--------|------------|
| `conjugation` | 5 | RF-06/RNF-04, RF-06.3, RF-01.3/.5 |
| `pluralization` | 4 | RF-01.4 |
| `search` | 4 | RF-03.1, RF-03.2 |
| `steno_representation` | 3 | RF-04.1 |

Total: 16 testes. Todos **compilam** (`cargo test --no-run` sai com codigo 0); a
falha e em tempo de execucao, no `todo!()`.

Consequencia: `cargo test` puro nunca fica verde ate a fase GREEN terminar. Um CI
que rodasse `cargo test` produziria um badge vermelho permanente, que e exatamente
o oposto do sinal desejado. Um badge sempre vermelho nao e um sinal, e ruido.

### Solucao adotada

Marcar os 16 testes com `#[ignore = "..."]`, citando o requisito que os desbloqueia.
`cargo test` pula testes ignorados por padrao, entao volta a ser verde e vira o
comando bloqueante do CI.

Duas alternativas foram descartadas:

- **Listar as suites verdes no YAML** (`--test config --test dictionary_io ...`).
  Nao toca no codigo Rust, mas a lista vive fora dele. Uma suite nova nasce fora do
  CI, em silencio, e ninguem percebe ate que ela quebre em producao.
- **Rodar tudo e aceitar o vermelho.** Honesto sobre o estado real, mas inutil como
  sinal de saude.

O `#[ignore]` mantem o conjunto RED documentado no proprio codigo, ao lado do teste,
e faz a suite nova nascer bloqueante por padrao. E o comportamento correto por
omissao.

### Efeito colateral desejado

Some a regra "nunca rode `cargo test` puro neste repositorio". O README ja promete
que `cargo test` "roda a suite de testes"; hoje essa promessa e falsa. Depois dessa
mudanca ela passa a ser verdadeira.

## 3. Estrutura do workflow

Arquivo unico: `.github/workflows/ci.yml`, nome `CI`.

O pacote Cargo esta em `stenust/`, nao na raiz do repositorio. Isso e resolvido uma
unica vez com `defaults.run.working-directory: stenust`, em vez de repetir `cd` ou
`--manifest-path` em cada step.

### Triggers

- `push` nos branches `develop` e `main`
- `pull_request` com alvo `develop` ou `main`

Branches de feature nao gastam minutos ate virarem PR. `develop` e coberto no push
porque o fluxo atual e merge local seguido de push, sem PR intermediaria.

### Concorrencia

Grupo por workflow + ref, com `cancel-in-progress: true`. Pushes em sequencia rapida
cancelam o run anterior em vez de empilhar.

## 4. Jobs

| Job | Runner | Comandos | Bloqueia |
|-----|--------|----------|----------|
| `lint` | `ubuntu-latest` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | sim |
| `test` | matriz: `ubuntu-latest`, `windows-latest` | `cargo test` | sim |
| `tdd-progress` | `ubuntu-latest` | `cargo test -- --ignored` | nao |

Os tres usam `actions/checkout@v4`, `dtolnay/rust-toolchain@stable` e
`Swatinem/rust-cache@v2`.

### `lint`

Formatacao e lint nao dependem de plataforma. Rodar nos dois OSes duplicaria trabalho
identico e faria um erro de formatacao falhar dois jobs, poluindo o sinal. Job proprio
tambem da uma falha nomeada (`lint`) em vez de esconder o erro dentro de um job
chamado `test`.

`--all-targets` inclui testes e benches no clippy, nao so o binario.

### `test`

A matriz cobre os dois ambientes que importam: Windows, onde o desenvolvimento
acontece, e Linux, alvo das partes especificas de Unix (permissoes de arquivo,
integracao com `$EDITOR`). O par tambem pega regressoes de path e de fim de linha.

`fail-fast: false`, para que uma falha no Windows nao esconda o resultado do Linux.

### `tdd-progress`

`continue-on-error: true`. Roda apenas os 16 ignorados, entao a saida e um painel
de progresso do TDD: os testes viram verdes um a um conforme a fase GREEN avanca,
sem nunca pintar o badge de vermelho.

Nao e decoracao. E o unico lugar onde se ve, sem rodar nada localmente, quanto do
escopo RED ainda falta.

## 5. Badge

Badge do workflow no README, logo abaixo do titulo e acima do aviso de
"em desenvolvimento ativo". Esse e o requisito original: estado visivel ao abrir o
repositorio, sem precisar abrir a aba Actions.

## 6. Impacto no codigo existente

| Arquivo | Mudanca |
|---------|---------|
| `.github/workflows/ci.yml` | novo |
| `stenust/tests/conjugation.rs` | 5 `#[ignore = "..."]` |
| `stenust/tests/pluralization.rs` | 4 `#[ignore = "..."]` |
| `stenust/tests/search.rs` | 4 `#[ignore = "..."]` |
| `stenust/tests/steno_representation.rs` | 3 `#[ignore = "..."]` |
| `README.md` | badge |

Nenhuma mudanca em `src/`. O comportamento do programa nao muda.

## 7. Estrategia de validacao

CI nao tem teste unitario. A validacao e por observacao direta, nesta ordem:

1. Localmente, antes de qualquer push: `cargo fmt --check`, `cargo clippy
   --all-targets -- -D warnings` e `cargo test` devem sair com codigo 0, e
   `cargo test -- --ignored` deve mostrar exatamente 16 testes executados com 16
   falhas.
2. Depois do push do branch, abrir uma PR contra `develop` e conferir que os tres
   jobs disparam, que `lint` e `test` ficam verdes nos dois OSes, e que
   `tdd-progress` falha sem derrubar o run.
3. Conferir que o badge do README renderiza verde.

O passo 1 e o que importa: se o CI falhar por algo que passava localmente, a causa
e ambiente (versao de toolchain, fim de linha), nao o codigo.

## 8. Fora de escopo

- Job de build de release ou publicacao de artefato. Nao ha release ainda.
- `cargo audit`, cobertura de codigo, `cargo mutants` no CI. O `.gitignore` ja
  preve `mutants.out`, mas mutation testing e caro demais para rodar a cada push.
- MSRV fixado ou matriz de versoes de toolchain. O projeto usa edition 2024 e
  acompanha a stable.
- Auto-merge, release drafter, changelog automatico.
