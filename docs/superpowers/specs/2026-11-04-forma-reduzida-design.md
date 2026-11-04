# Forma Reduzida do Esteno - Design

**Status:** aprovado (brainstorming)

**Requisitos:** RF-04.1, RF-04.3, RF-04.4 e RF-04.5 (forma reduzida), RNF-02 (busca sem latência). O RF-04.2 (sugestão de estenos por algoritmo ou LLM) fica fora deste design.

**Objetivo:** a tela de busca passa a exibir o esteno na forma canônica ou na forma reduzida, uma por vez. A forma padrão vem do arquivo de configuração, e uma tecla alterna a forma em tempo real durante a execução. A busca procura na forma que está na tela. O dicionário continua gravando e lendo só a forma canônica.

---

## 1. Intenção

A forma canônica mostra as teclas físicas do toque (`PRABGS`). A forma reduzida mostra a leitura que a apostila ensina (`PRAMS` = paramos): cada acorde que representa uma letra aparece como essa letra, e os grupos vocálicos aparecem como as vogais que representam.

Na busca, o usuário lê o esteno reduzido e entende o som que ele representa. Assim ele consegue "estudar" o próprio dicionário. Na esteira de adição o usuário digita e confere teclas reais, então a forma reduzida confundiria. Por isso ela existe só na busca.

---

## 2. Escopo

### Metas

- Regra de redução determinística, no domínio (`domain::steno`), coberta por testes com exemplos da apostila.
- Opção `busca_forma_reduzida` no `config.toml`, que define a forma padrão da busca.
- Tecla `Tab` na tela de busca, que alterna canônica ↔ reduzida em tempo real.
- Lista de resultados exibida na forma ativa.
- Busca por esteno feita na forma ativa.
- Linha de dica da busca mostrando a tecla e a forma ativa.

### Fora do escopo

- Forma reduzida em qualquer tela da esteira (entrada, flexões, plural, feminino, substantivação, revisão do lote) e em mensagens de conflito. Essas telas continuam sempre canônicas.
- Gravar a escolha da tecla no arquivo de configuração.
- Digitar ou editar um esteno na forma reduzida e convertê-lo para a canônica.
- Reduzir artifícios de terminação (`WP` = rr, `RWP` = mp, `RWBG` = asmo, `SKTFPLR` = lh etc.). Eles passam pelas regras de letra normalmente (seção 4.4).
- RF-04.2.

### Anti-metas

- A forma reduzida nunca chega ao arquivo do dicionário nem ao caminho de escrita. Se um esteno reduzido for gravado, o dicionário fica corrompido para o Plover.
- A alternância nunca altera o `config.toml`.

---

## 3. Comportamento (decidido com o usuário)

### 3.1 Configuração

Chave nova, no nível raiz do `config.toml`:

```toml
busca_forma_reduzida = true
```

- `true`: a busca abre na forma reduzida.
- `false` ou ausente: a busca abre na forma canônica (RF-04.3).
- Valor de tipo errado segue o tratamento de erro de configuração que já existe para as outras chaves.
- O `config.example.toml` documenta a chave.

### 3.2 Alternância em tempo real

- Na tela de busca, `Tab` alterna entre canônica e reduzida.
- A troca vale só para a execução corrente (RF-04.4). Ao fechar e abrir o Stenust, volta o valor da configuração.
- Decisão do designer: o estado da forma vive no `Model`, não no `SearchState`. Assim, sair da busca e voltar na mesma execução mantém a última escolha. Esse comportamento atende ao "vale só para a execução corrente" do RF-04.4.
- Ao alternar, os resultados são recalculados na hora com a consulta atual, porque a busca depende da forma (3.3). Decisão do designer: a rolagem volta ao topo, como acontece quando a consulta muda, porque a lista pode mudar inteira.

### 3.3 Busca na forma ativa

- Forma canônica: a busca por esteno compara a consulta com o esteno canônico, como hoje.
- Forma reduzida: a busca por esteno compara a consulta com o esteno reduzido. Digitar `KI` encontra a entrada `KEU`. Digitar `KEU` não encontra mais essa entrada, porque a tela não mostra `KEU`.
- A busca pela tradução não muda em nenhuma das formas.
- As regras de comparação que já existem (minúsculas, acentos, espaço final) valem igual nas duas formas.

### 3.4 Exibição

- A lista de resultados mostra `"<esteno na forma ativa>": "<tradução>"`. O número da linha do JSON não muda.
- A contagem de resultados não muda de formato.
- Linha de dica, no padrão das outras telas:
  - canônica: `Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (desligada)`
  - reduzida: `Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (ligada)`
  - Decisão do designer: o texto exato. O usuário pediu a tecla e a forma ativa na linha de dica.

---

## 4. Regra de redução

A redução atua toque a toque. Um esteno com `/` é reduzido em cada toque, e os `/` são mantidos. Cada toque é interpretado com o mesmo parser da canonicalização (`parse_stroke` em `domain::steno`). Os bancos ficam separados, então um `R` esquerdo nunca é confundido com um `R` direito. A redução não faz substituição de texto na string do toque.

### 4.1 Fonte das regras

- Os acordes de cada letra vêm da apostila (Lições 2, 8, 13, 15, 16, 18, 19, 20, 21 e 22) e da tabela do usuário (`material_estudo/anotacoes/alfabeto_soletracao.md`, repositório `estenotipia-portugues`). As duas fontes concordam.
- Os grupos vocálicos vêm da Lição 5.
- A apostila não é consistente na própria notação: o mesmo acorde às vezes aparece cru. O usuário escolheu sempre reduzir, com as regras abaixo.
- Correção do design de substantivação (2026-11-03): o `F` final da apostila é a tecla `W` sozinha (Lição 8: "Será impressa a letra W, que representa o -F"), e não o acorde `RW`.

### 4.2 Banco esquerdo

Acordes aplicados nesta ordem de prioridade. Cada acorde só se aplica se todas as suas teclas estiverem no toque e ainda não tiverem sido consumidas por um acorde anterior. As teclas que sobram ficam como estão.

| Prioridade | Acorde | Letra |
|---|---|---|
| 1 | `FPLR` | J |
| 2 | `KTFP` | G |
| 3 | `SLR` | X |
| 4 | `KT` | D |
| 5 | `TP` | B |
| 6 | `FP` | M |
| 7 | `LR` | N |
| 8 | `TF` | V |
| 9 | `SK` | C |

- Maior acorde primeiro. Entre os acordes de 4 teclas, `FPLR` vem antes de `KTFP`, que é decisão do designer: esses dois só se sobrepõem num toque com `KTFPLR`, que não aparece no dicionário pessoal.
- `KT` vem antes de `SK`, como o usuário pediu: `SKT` vira `SD`, como em `SDUV` = sem dúvida (Lição 15).

### 4.3 Banco direito

| Prioridade | Acorde | Letra |
|---|---|---|
| 1 | `RWBP` | X |
| 2 | `BPGH` | J |
| 3 | `BP` | N |
| 4 | `BG` | M |
| 5 | `GH` | L |
| 6 | `PH` | K |
| 7 | `W` | F |

- `W` vira F sempre que não fizer parte de `RWBP`, como o usuário pediu, mesmo quando a apostila escreve V (`VOV/ER`) ou deixa `W` cru (`ROEWP`).

### 4.4 Posição das letras e fronteira

- Cada letra produzida ocupa a posição da primeira tecla do seu acorde na ordem canônica do banco (`S K T F P L R` à esquerda, `R W B P G H T S D Z` à direita). As teclas que sobram mantêm a posição delas.
- O hífen segue a regra do layout: aparece só quando o toque não tem vogal nem `*` e tem teclas à direita.
- Exemplos derivados da regra (para teste):

| Canônico | Reduzido | Origem |
|---|---|---|
| `PRABGS` | `PRAMS` | paramos (Lição 7) |
| `KTLRAOEPH` | `DNEIK` | de maneira que (Lição 21) |
| `KFPUBP` | `KMUN` | comunicar (Lição 21) |
| `AWBP` | `AFN` | afinal (Lição 21) |
| `KAOBPT` | `KAONT` | acontecer (Lição 21) |
| `LRAEUGHS` | `NAILS` | análise (Lição 21) |
| `TAEUPHS` | `TAIKS` | táxi (Lição 19: a apostila escreve `TAEUKS`; aqui a regra 4.5 reduz `AEU`) |
| `RAOEUP` | `RUIP` | república (Lição 7) |
| `FRA*BPG` | `FRA*NG` | franca (Lição 21) |
| `SKTUW` | `SDUF` | sem dúvida (dicionário pessoal) |
| `-BG` | `-M` | toque só à direita mantém o hífen |
| `TP-BG` | `B-M` | toque sem vogal |

### 4.5 Vogais e asterisco

O asterisco aparece sempre e nunca inverte vogais. O `*` também marca feminino e acento. Por exemplo, `O*U` no pretérito (`preterito_ele` no config) seria lido como "UO" se fosse invertido.

Sem `*` no toque, o bloco de vogais segue esta tabela (Lição 5). Qualquer outro bloco fica como está.

| Vogais | Reduzido |
|---|---|
| `AOEU` | `UI` |
| `AOE` | `EI` |
| `AEU` | `AI` |
| `OEU` | `OI` |
| `EU` | `I` |

Com `*` no toque, só `EU` vira `I`, e o resto do bloco fica igual:

| Canônico | Reduzido |
|---|---|
| `*EU` | `*I` |
| `A*EU` | `A*I` |
| `O*EU` | `O*I` |
| `AO*EU` | `AO*I` |
| `AO*E` | `AO*E` |

- `*EU` sozinho vira `*I`, e não `I`. A Lição 4 diz que o I "jamais pode prescindir do asterisco", e a apostila escreve `ROEWP/*I` (recorri) e `VOV/*I` (envolvi).

### 4.6 Toques que não são reduzidos

- Toques com `#` ou dígitos (barra de números) ficam como estão.
- Decisão do designer: um toque com qualquer caractere fora do layout (`S K T F P L R A O * E U W B G H D Z -`) também fica como está. Um dicionário escrito à mão pode ter estenos fora do padrão, e reduzir metade de um toque desses geraria lixo.
- A forma canônica de um esteno é a string gravada no dicionário. Decisão do designer: a redução parte dessa string, pelo parser. A string não é canonicalizada antes de ser exibida na forma canônica.

---

## 5. Restrições

- Arquitetura TEA (`docs/architecture.md`): a alternância é uma `Message`, o estado está no `Model`, e a view só lê.
- `domain` não depende de `app` nem de `ui`.
- RNF-02: o dicionário pessoal tem cerca de 2.500 entradas. Calcular a forma reduzida de cada entrada a cada tecla é barato. Se não for, a forma reduzida pode ser calculada uma vez por entrada.
- O teste RED `tests/steno_representation.rs` muda:
  - `*EU` passa a esperar `*I`, conforme 4.5;
  - o teste `presents_canonical_and_reduced_forms_together` é renomeado, porque o RF-04.1 agora exige uma forma por vez.

---

## 6. Testes esperados

- Domínio: cada linha das tabelas 4.2, 4.3 e 4.5, os exemplos de 4.4, toques com vários `/`, toque com `#`, prioridade `KT` antes de `SK`, `RWBP` antes de `BP` e `W`.
- Configuração: chave ausente vale `false`, `true` e `false` explícitos, tipo errado gera erro.
- TEA: `Tab` na busca alterna a forma; a busca começa na forma configurada; a forma persiste ao sair e voltar à busca; ao alternar, os resultados são recalculados; a busca reduzida encontra `KI` em `KEU` e não encontra `KEU`.
- Mapeamento de teclas: `Tab` na busca gera a mensagem de alternância e não insere caractere na consulta.
- UI: a lista mostra a forma ativa; a linha de dica mostra `(ligada)` ou `(desligada)`.
- Garantia de RF-04.5: depois de alternar a forma e buscar, o dicionário em memória e o arquivo continuam com os estenos canônicos.

---

## 7. Fica com quem implementa

- Nome das funções e tipos, e se a redução fica em `Steno::reduced` ou numa função livre ao lado de `canonicalize_stroke`.
- Como a função de busca recebe a forma ativa (parâmetro, enum ou closure).
- Se a forma reduzida é calculada sob demanda ou guardada.
