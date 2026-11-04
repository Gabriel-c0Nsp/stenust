# Substantivação Verbal - Design

**Status:** aprovado (brainstorming)

**Requisitos:** RF-01.9 a RF-01.15 (substantivação na esteira do verbo), RF-01.6 e RNF-01 (conflito reativo), RF-01.8 (pular etapa). Estende a esteira de conjugação (designs de 2026-07-23 e 2026-08-10).

**Objetivo:** a esteira do verbo ganha dois passos finais. O primeiro é a substantivação: o esteno é sugerido como raiz + `-S` e a palavra é digitada do zero. O segundo é o plural da substantivação, com esteno `-SZ` e palavras vindas do pluralizador. O plural só existe quando a substantivação é aceita.

---

## 1. Intenção

Na teoria (Lição 11 da apostila, §11 de `docs/anotacoes.md`), a palavra substantivada usa a abreviação do verbo, o radical, e acrescenta o `-S` final no mesmo toque: `OIF/AR` = oficiar, `OIFS` = ofício. O esteno é previsível, a palavra não (certificar → certidão, aproveitar → proveito). Por isso a ferramenta sugere o esteno e deixa a palavra para o usuário.

Fazer isso dentro da esteira do verbo evita uma segunda passagem pelo menu de substantivo e mantém o verbo e a forma substantivada no mesmo lote.

---

## 2. Evidência do dicionário pessoal

Levantamento em `consp-dict.json` (dicionário real do usuário, repositório `estenotipia-portugues`): 45 verbos têm infinitivo `/AR`, `/ER` ou `/IR`. Em 7 deles, a raiz + `-S` já está mapeada:

| raiz | verbo | raiz + S | palavra |
|---|---|---|---|
| `TERBG` | terminar | `TERBGS` | terminal (`TERBGSZ` = terminais) |
| `KERW` | conferir | `KERWS` | conferência |
| `KAER` | carecer | `KAERS` | carência |
| `ST` | estabelecer | `ST-S` | estabelecimento |
| `PROEUP` | apropriar | `PROEUPS` | próprio |
| `ABPH` | amanhecer | `ABPHS` | amanhã |
| `KAOT` | acontecer | `KAOTS` | questão |

- `TERBGSZ` = terminais confirma o plural em `-SZ`.
- `KAOTS` = questão é um conflito real do RF-01.15: a sugestão para acontecer já está ocupada por outra palavra.
- A apostila escreve muitas vezes na forma abreviada: `I` no lugar de `EU` e `F` no lugar de `RW` no banco direito (`OIF`, `REF`, `REFS`). Esse `F` é só uma representação: fisicamente, ele é a combinação `RW`, e o layout do Stenust não tem `F` no banco direito. No dicionário pessoal, `RERW` = refiro e `RERWS` = referência, o `REFS` da apostila. Nenhuma das raízes do dicionário usa `I` ou `F` à direita. A feature trabalha só com o layout (`docs/layout_estenografia_brasileira.md`), não depende do RF-04, e os exemplos deste documento seguem o layout.
- 3 raízes já terminam em `S` e 4 terminam em `D` ou `Z` (`ABPD`, `PERD`, `AD`, `KTEUZ`). A seção 4 trata esses casos.

---

## 3. Fluxo na esteira (decidido com o usuário)

O contador soma as flexões habilitadas, a substantivação e o plural dela. O total fica fixo desde o primeiro passo. Com as 13 flexões padrão, o total é 15.

| passo | rótulo | esteno sugerido | palavra sugerida |
|---|---|---|---|
| 1 a 13 | `Flexão 4/15: gerundio` (formato atual) | do motor de conjugação | do motor de conjugação |
| 14 | `Substantivação 14/15` | raiz + `-S` | vazia |
| 15 | `Plural da substantivação 15/15` | plural do esteno aceito no passo 14 | candidatas de plural da palavra aceita no passo 14 |

**Substantivação (passo 14):**
- A palavra começa vazia. Ao chegar no passo, o foco fica no campo palavra.
- Enter com a palavra vazia não avança. É a regra de campo incompleto que as outras etapas já usam.
- Pular (Ctrl+→) encerra a esteira e vai para a revisão do lote. O passo 15 não aparece: o usuário vê `14/15` e cai na revisão.
- Aceitar (Enter) leva ao passo 15. As sugestões do plural saem do que foi aceito, inclusive de um esteno que o usuário editou.

**Plural da substantivação (passo 15):**
- O esteno sugerido é o primeiro resultado de `pluralize_steno` sobre o esteno aceito: `TERBGS` → `TERBGSZ`, `SP-S` → `SP-SZ`.
- As palavras sugeridas são `pluralize_word` sobre a palavra aceita. Quando há mais de uma, Ctrl+↑/↓ navega entre elas, com o mesmo mecanismo do gerúndio.
- O foco fica no campo palavra.
- Aceitar ou pular leva à revisão.

**Voltar (Ctrl+←), para todos os passos da esteira:**
- Voltar um passo mostra o que foi aceito naquele passo. Se o passo foi pulado, mostra a sugestão.
- Isso muda o comportamento atual das 13 flexões. Hoje voltar sempre recarrega a sugestão. O usuário aprovou a mudança, porque na substantivação a sugestão é vazia e voltar apagaria a palavra digitada.
- As candidatas do passo continuam carregadas. O índice da candidata aponta para a candidata igual ao texto restaurado, ou para 0 quando nenhuma é igual.
- Exemplo: em terminar (`TERBG`), o usuário aceita a substantivação "terminal" e, no passo 15, volta. O passo 14 reabre com `TERBGS` e "terminal".

**Conflito:**
- A detecção é a mesma das outras etapas: contra o dicionário e contra as entradas já decididas na esteira.
- O conflito aparece já na chegada ao passo, com a palavra vazia. Em acontecer (`KAOT`), o passo 14 abre com `KAOTS = questão (conflitando...)`.
- O código atual já faz isso: com a palavra vazia, `detect_conflict` acusa qualquer esteno mapeado.

**Revisão:**
- "Voltar a editar" reconstrói a esteira inteira, já com os dois passos novos.
- Abortar (Esc) não muda.

**Dicas no rodapé:** a regra atual continua valendo. Sem candidatas, a tela usa `HINT`. Com mais de uma candidata, usa `HINT_COM_CANDIDATAS`.

---

## 4. Domínio

### `domain::steno::add_final_s`

Função nova, no molde de `add_asterisk`. Ela parseia o toque, insere `S` no banco direito quando o `S` ainda não está lá e renderiza na ordem canônica. Concatenar strings quebra: `SP` + `S` cairia inteiro no banco esquerdo, em vez de `SP-S`.

| entrada | saída | observação |
|---|---|---|
| `TERBG` | `TERBGS` | terminal, no dicionário pessoal |
| `RERW` | `RERWS` | referência, no dicionário pessoal (`REFS` na apostila) |
| `SP` | `SP-S` | toque sem vogal ganha o hífen |
| `-R` | `-RS` | |
| `ABPD` | `ABPSD` | o `S` vem antes do `D` na ordem canônica |
| `KTEUZ` | `KTEUSZ` | o `S` vem antes do `Z` |
| `ST-S` | `ST-S` | idempotente; a sugestão fica igual à raiz e aparece como conflito com o `presente_eu` |
| ` TERBG` | `TERBGS` | espaço descartado, como em `add_asterisk` |

A app chama `add_final_s(&state.raiz_steno)`. A raiz é a mesma que o motor de conjugação usa: o esteno digitado na tela de entrada, mesmo que o usuário tenha editado o esteno do passo `presente_eu`.

### `domain::pluralize::pluralize_steno`

Hoje, um esteno terminado em `Z` vira `...SZ` trocando o `Z` final. Para `KTEUSZ` (substantivação de `KTEUZ`), isso gera `KTEUSSZ`, um toque inválido. Correção: um esteno terminado em `SZ` devolve ele mesmo. Não há tecla para distinguir o plural. A sugestão igual ao singular aparece como conflito com a entrada do passo 14, e o usuário edita.

Raiz terminada em `D` gera plural em `DZ`, não em `SZ`: `ABPSD` → `ABPSDZ`, na ordem canônica. Isso é esperado e não muda.

---

## 5. Estado e reducer (camada `app`)

`ConjugationState.flexoes` continua sendo só a saída do motor de conjugação. Os dois passos novos são derivados da posição, num único ponto (`app/model.rs`):

```rust
pub enum VerbStep<'a> {
    Flexao(&'a Flexao),
    Substantivacao,
    PluralSubstantivacao,
}

impl ConjugationState {
    pub fn total_steps(&self) -> usize {
        self.flexoes.len() + 2
    }

    pub fn current_step(&self) -> Option<VerbStep<'_>> {
        // index < flexoes.len()   -> Flexao(&flexoes[index])
        // index == flexoes.len()  -> Substantivacao
        // index == len + 1        -> PluralSubstantivacao
        // além disso              -> None
    }
}
```

**`load_step`** passa a decidir pelo `current_step`:
- `Flexao`: comportamento atual.
- `Substantivacao`: esteno = `add_final_s(raiz_steno)`, palavra vazia, sem candidatas, índice 0, foco na palavra.
- `PluralSubstantivacao`: lê a entrada aceita em `decided.last()`. Esteno = primeiro resultado de `pluralize_steno`. Candidatas = `pluralize_word`, palavra = primeira candidata, índice 0, foco na palavra.

**`advance_conjugation`:** depois de registrar a decisão, a esteira termina em dois casos:
- `index >= total_steps()`;
- o passo decidido era a `Substantivacao` e a decisão foi pular (`None`).

O resto do encerramento não muda: as decisões vão para `pending` e o fluxo segue para `ReviewingBatch` com `verb_raiz`.

**`PreviousConjugacao`:** recua o índice, retira a última decisão e chama `load_step`. Se a decisão retirada era uma entrada aceita, restaura esteno e palavra no campo e recalcula o índice da candidata (seção 3).

**`start_conjugation` e `activate_review`** continuam como estão: os dois chamam `load_step`, então já pegam os passos novos.

**Sem flexão habilitada:** se o config desabilitar todas as flexões, `flexoes` fica vazio e o comportamento atual se mantém. Não há esteira, e portanto não há substantivação.

---

## 6. Tela (`ui/screens/conjugation_step.rs`)

Só o rótulo muda. Ele passa a vir de `current_step` e `total_steps`:

- `Flexao(f)` → `Flexão {pos}/{total}: {f.slot}`
- `Substantivacao` → `Substantivação {pos}/{total}`
- `PluralSubstantivacao` → `Plural da substantivação {pos}/{total}`

A coluna de sugestões e as dicas seguem a regra atual: a coluna aparece com mais de uma candidata.

---

## 7. Testes

**Domínio:**
- `tests/steno_canonical.rs`: os casos de `add_final_s` da tabela da seção 4, incluindo a idempotência.
- `tests/pluralization.rs`: `TERBGS` → `TERBGSZ`, `SP-S` → `SP-SZ` e `KTEUSZ` → `KTEUSZ`.

**App (`tests/tea_transitions.rs`):**
- Depois da última flexão, a esteira chega na substantivação: esteno raiz + `-S`, palavra vazia, foco na palavra.
- Enter com a palavra vazia não avança.
- Conflito na chegada, com a palavra vazia, contra o dicionário.
- Conflito contra uma entrada já decidida (raiz terminada em `S`).
- Pular a substantivação leva à revisão, sem passo de plural e sem a entrada no lote.
- Aceitar leva ao plural com esteno `-SZ` e candidatas de `pluralize_word`. Aceitar o plural leva à revisão com as duas entradas.
- O plural deriva do esteno e da palavra aceitos, inclusive quando editados.
- Voltar do plural reabre a substantivação com a palavra digitada.
- Voltar a uma flexão aceita com valor editado restaura o valor editado. Voltar a uma flexão pulada mostra a sugestão.
- "Voltar a editar" reconstrói a esteira e chega de novo na substantivação.
- Os testes atuais que esperam a revisão logo depois da última flexão ganham um `SkipConjugacao` a mais (pular a substantivação).

**UI (`tests/ui_widgets.rs`, TestBackend):**
- Rótulos `Flexão 1/15: ...`, `Substantivação 14/15` e `Plural da substantivação 15/15`.
- Pipeline real: KeyEvent → map → update → render, chegando na substantivação.

---

## Fora de escopo

- **Substantivação configurável no TOML** (ligar, desligar, template): os requisitos não pedem. Pular cobre o caso de verbo sem forma substantivada.
- **Sugestão da palavra substantivada:** o RF-01.11 exige o campo vazio.
- **Exceções da apostila** (`SUF` = suficiência, `SFRUT` = usufruto): o usuário edita o esteno sugerido.
- **Raiz com mais de um toque:** a canonicalização atual já assume toque único. Nada muda aqui.
- **RF-04, forma reduzida:** segue em outra branch.
- **Substantivação em outras categorias:** o RF-01.9 restringe a etapa aos verbos.

---

## Decisões de implementação (tomadas pelo designer, não pelo usuário)

- Os passos novos ficam dentro de `ConjugatingVerb`, não numa tela ou `AppFlow` próprios. O motivo é reaproveitar pular, voltar, conflito contra `decided`, candidatas de palavra e a reconstrução pela revisão.
- Os passos são derivados por posição em `ConjugationState::current_step`, não por uma lista de passos explícita. `flexoes` continua significando "saída do motor", e a conta de índice fica num lugar só.
- A substantivação não entra como slot do `ConjugationTable`: o `validate` exige `{raiz}` na palavra e o `expand_steno` ignora texto colado ao `{raiz}`.
- A operação de esteno fica em `domain::steno::add_final_s`, sem módulo `substantivize` próprio, porque não existe regra de palavra para acompanhar.
- O foco vai para o campo palavra nos dois passos novos.
- A correção de `pluralize_steno` para esteno terminado em `SZ` entra nesta feature, porque a substantivação de raiz terminada em `Z` cai nela.
- Sem flexão habilitada, não há esteira nem substantivação, como hoje.
