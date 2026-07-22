# Spec: Fluxo transacional de adicao com tela de revisao

**Data:** 2026-07-21
**Branch de trabalho:** `feat/transactional-add` (merge em `develop`)
**Arquitetura de referencia:** `docs/architecture.md`
**Requisitos:** RNF-03 (escrita transacional), RF-01.6 (varredura de conflito), RF-01.7 (usuario altera antes de confirmar)

---

## 1. Objetivo

Hoje `Message::ConfirmEntry` insere a entrada no dicionario e emite
`Effect::SaveDictionary` na mesma tecla. Um Enter grava direto no arquivo do
usuario, sem revisao e sem desfazer.

Esta fatia troca isso por um fluxo transacional: a entrada confirmada vai para um
lote pendente em memoria, uma tela de revisao lista o que sera gravado, e o disco
so e tocado quando o usuario escolhe Salvar. Cancelar descarta o lote inteiro e
nao escreve nada.

O ganho imediato e a confirmacao antes da escrita. O ganho estrutural e a base
para a esteira de sugestoes: pluralizacao (RF-01.4) e flexao verbal (RF-06) geram
varias entradas derivadas de uma entrada base, e essas entradas precisam ser
gravadas juntas ou nenhuma. Sem o lote, uma esteira interrompida no meio deixaria
o dicionario meio escrito.

Esta e a **fatia 1 de 2**. A fatia 2 encaixa a pluralizacao, que passa a empilhar
mais itens no lote que esta fatia constroi.

## 2. Escopo

Dentro:
- `Model.pending: Vec<Entry>`, o lote.
- `AppFlow::ReviewingBatch { selection: usize }`, estado novo.
- `ConfirmEntry` deixa de inserir e de emitir efeito; passa a empilhar.
- `screens/review_batch.rs`, tela nova.
- `map_review_key`, mapeamento proprio.
- Reescrita dos testes de caracterizacao de `ConfirmEntry`.
- Testes: `tea_transitions`, `input_mapping`, `ui_widgets`.

Fora (fatia 2 e alem):
- Pluralizacao e a esteira de sugestoes. Secao 7 registra o que ja foi decidido
  sobre elas, para nao se perder, mas nada disso e construido aqui.
- Resolucao de conflito dentro da tela de revisao. Conflito continua sendo
  bloqueado na entrada base, em tempo real, como ja acontece.
- Edicao de uma entrada especifica do lote. Com lote de tamanho 1, "Voltar a
  Editar" e inequivoco.
- Desfazer apos gravar.

## 3. Estado

```rust
pub enum AppFlow {
    Browsing,
    AddMenu { selection: usize },
    AddingEntry(AddEntryState),
    ReviewingBatch {
        selection: usize,
        category: Option<WordCategory>,
    },
    ResolvingConflict,
    Searching(SearchState),
}
```

`ReviewingBatch` carrega a `category` porque `ConfirmEntry` destroi o
`AddEntryState` ao trocar de flow, e "Voltar a Editar" precisa reconstruir esse
estado fielmente. Hoje `category` e escrita e nunca lida, entao perde-la passaria
despercebido; a fatia 2 depende dela para decidir se o passo de plural aparece,
porque verbo nao recebe. Carregar agora evita um bug silencioso depois.

```rust
pub struct Model {
    pub running_state: RunningState,
    pub dictionary: Dictionary,
    pub flow: AppFlow,
    pub menu_selection: usize,
    pub conflicts: Vec<Conflict>,
    pub pending: Vec<Entry>,
}
```

`pending` fica no topo do `Model`, ao lado de `conflicts`, e nao dentro de
`AddEntryState`. Ele sobrevive a saida da tela de edicao, e precisa ser
descartavel por inteiro no Cancelar.

`AppFlow` ganhar uma variante forca tratamento explicito em `map_key` e em `view`,
porque ambos ficaram exaustivos sobre `AppFlow` na fatia anterior. Isso e a rede
funcionando: o compilador nao deixa a variante nova cair num ramo coringa, que foi
a causa dos dois becos sem saida ja corrigidos neste projeto.

**Nenhuma mensagem nova.** `MenuUp`, `MenuDown`, `MenuActivate` e `Cancel` ja
existem e ja sao roteadas por `model.flow`. A tela de revisao e um menu de tres
itens, entao reusa ate o widget `Menu`.

## 4. Fluxo

```
entrada base (add_entry, sem mudanca visual)
  |  conflito em tempo real segue bloqueando aqui, como hoje
  |
  Enter -> valida, empilha em model.pending, NAO escreve
  v
ReviewingBatch
  lista o que sera gravado
  > Salvar            insere tudo, limpa pending, Effect::SaveDictionary, -> AddMenu
    Voltar a Editar   tira do pending, recarrega nos campos, -> AddingEntry
    Cancelar          limpa pending, -> AddMenu, nada escrito
  Esc = Cancelar
```

`ConfirmEntry` passa a:

1. Recusar entrada incompleta, como hoje.
2. Recusar entrada em conflito, como hoje.
3. Empilhar o par em `model.pending` e ir para `ReviewingBatch`, com `selection: 0`
   e a `category` do `AddEntryState` que esta sendo encerrado.
4. Devolver `None` como efeito, **sempre**.

O unico emissor de `Effect::SaveDictionary` passa a ser o item Salvar, que tambem
volta para `AddMenu { selection: 0 }`, como `ConfirmEntry` ja fazia.

**Voltar a Editar** remove a entrada de `pending` e reconstroi
`AddingEntry(AddEntryState)` com o esteno e a palavra dessa entrada, mais a
`category` carregada em `ReviewingBatch`. Remover do lote e o que impede que
confirmar de novo empilhe duas vezes.

## 5. Tela de revisao

```
_top_pad   Length(1)
header     Length(1)    "Entradas a salvar (1) em <caminho>:"
_gap       Length(1)
list       Min(0)       entradas pendentes
_gap       Length(1)
menu       Length(3)    Salvar / Voltar a Editar / Cancelar
hint       Length(1)    "Salvar: <Enter> | Navegar: <setas> | Cancelar: <Esc>"
```

Sem `TitleBanner`: o lote cresce quando a esteira chegar, e sete linhas de banner
doeriam justamente quando a tela mais importa.

Sem o widget `Footer`, porque a linha de baixo e das instrucoes de navegacao,
seguindo o padrao do `add_entry`. O caminho do dicionario, que e a informacao que
o `Footer` traria e que importa no instante anterior a uma escrita, entra no
cabecalho. O usuario ve em qual arquivo vai gravar sem gastar a linha do rodape.

Cabecalho no singular e no plural ("1 entrada" / "N entradas"), como o contador da
tela de busca.

A lista renderiza inline no screen (`Vec<Line>` -> `Paragraph`) e **nao** reusa
`ResultList`. Aquele widget e acoplado a `&Dictionary` mais indices, porque deriva
o numero de linha do indice; entradas pendentes ainda nao estao no arquivo e nao
tem linha. Formato sem numero:

```
  Entradas a salvar (1) em ~/plover/main.json:

     "OR": "hora"

   > Salvar
     Voltar a Editar
     Cancelar
```

Chave e valor passam por `entry::quote`, como no `ResultList`, para exibir
exatamente o que sera gravado.

## 6. Teclas

`map_review_key`, novo braco em `map_key`:

```
Up / k        -> MenuUp
Down / j      -> MenuDown
Enter         -> MenuActivate
Esc           -> Cancel
```

**Sem `q`.** Nas outras telas de menu `q` encerra o programa. Aqui isso
descartaria um lote pendente em silencio, sem o usuario perceber que perdeu
trabalho. Deixar `q` sem mapeamento obriga a sair pelo Cancelar, que e explicito.

## 7. Decisoes ja tomadas para a fatia 2

Registradas aqui para nao se perderem entre uma fatia e outra. Nada nesta secao e
construido agora.

**Pre-condicao de conflito.** `detect_conflict` compara contra `model.dictionary`.
Com o lote, nada foi escrito ainda, entao a checagem em tempo real de uma entrada
derivada **nao enxerga** as outras entradas do proprio lote. Com lote de tamanho 1
isso nao pode ocorrer, e a checagem atual segue correta. A fatia 2 tem como
pre-condicao estender o haystack para `dicionario` uniao `pending`, senao duas
entradas do mesmo lote podem colidir e passar batido.

**Voltar a Editar com lote maior que 1** vai precisar escolher qual entrada
editar. Hoje e inequivoco.

**Assinaturas do dominio de plural**, decididas a partir dos 30 pares
singular/plural extraidos do dicionario real:

```rust
pub fn pluralize_word(word: &str) -> Vec<String>
pub fn pluralize_steno(steno: &str) -> Vec<String>
```

Os testes RED atuais em `tests/pluralization.rs` fixam `-> String` e precisam ser
reescritos: um palpite so nao atende, porque `-ao` tem tres plurais possiveis.

Regra do esteno, com evidencia no dicionario:

| Termina em | Plural | Exemplo |
|---|---|---|
| `D` ou `S` | `+Z` | `TOD` -> `TODZ` |
| `Z` | `S` antes do `Z` | `AZ` -> `ASZ` |
| resto | `+S` | `TFEUH` -> `TFEUHS` |

O caso do `Z` **nao esta em `anotacoes.md`**. Foi descoberto nos dados, com tres
confirmacoes independentes (`A*Z`->`A*SZ`, `AZ`->`ASZ`, `KOEUZ`->`KOEUSZ`), e faz
sentido fonetico: aquele `Z` final e o marcador de "S com som de Z" da secao 12.2,
logo faz parte do radical e o `S` de plural entra antes dele.

Quatro dos trinta pares (`ABPT`->`AT`, `L`->`L-S`, `E`->`LRET`,
`SAOEUTS`->`SEUHTS`) sao brevegramas arbitrarios e nao derivam de regra. Isso
confirma que a funcao e sugestao, nunca autoridade.

Regra da palavra, primeira que casar vence:

| Terminacao | Sugestoes |
|---|---|
| `-cao`, `-sao`, `-ssao`, `-zao` | `-oes` |
| `-ao` (outras) | `-oes`, `-aos`, `-aes` |
| `-m` | `-ns` |
| `-al` `-el` `-ol` `-ul` | `-ais` `-eis` `-ois` `-uis` |
| `-r` `-z` `-n` | `+es` |
| `-s` | a propria palavra, e `+es` |
| `-x` | invariavel |
| vogal | `+s` |

`-il` fica de fora de proposito: `funil`->`funis` e `fossil`->`fosseis` divergem
pela silaba tonica, que nao se deriva da grafia sem dicionario. Cai no `+s` e o
usuario corrige.

**A esteira.** `AddEntryState.flexao_index` e as mensagens `AdvanceFlexao` e
`SkipFlexao` ja existem e nunca tiveram consumidor; a fatia 2 finalmente os usa.
O passo de pluralizacao so aparece para nao-verbos, porque a entrada base de um
verbo e a primeira pessoa (`escrevo`) e pluralizar isso da ruido; verbo recebe a
esteira de conjugacao, que e outra fatia.

**Foco de coluna.** Nos prototipos, `[1]` e `[2]` sao indicador de foco, nao
rotulo fixo: a coluna ativa fica verde e recebe o cursor. E o mesmo foco que
`<Tab>` alterna entre os dois campos de texto, entao reusa o `AddField` existente,
sem estado novo. `+` e `-` movem a selecao dentro da coluna focada.

**Input independente da sugestao.** Num dos prototipos o campo esteno contem
`-R/EUR` enquanto as sugestoes sao `-R/AR`, `-R/ER` e `-R/*EUR`. A sugestao
preenche o campo, mas o usuario digita por cima livremente.

**Teclas da esteira.** Sao tres acoes, nao duas. Aceitar e pular movem o cursor da
esteira do mesmo jeito, mas diferem no que fazem com o lote:

```
Enter        aceita o par que esta nos campos, empilha no lote e avanca
Ctrl+Right   pula: avanca sem empilhar nada
Ctrl+Left    volta ao passo anterior
Esc          aborta a esteira inteira
+ / -        movem a selecao dentro da coluna focada
?            ajuda
```

Pular existe porque o usuario nao vai querer cadastrar toda flexao sugerida, e e o
que a RF-01.8 pede: "pular etapas de flexao individualmente por meio de botao ou
atalho de teclado dedicado".

`Message::AdvanceFlexao` e `Message::SkipFlexao` ja existem como mensagens
separadas e nunca consumidas. Elas sao exatamente essa distincao; nao colapsar as
duas numa so.

Os prototipos mapeiam pular e voltar em setas nuas, mas a mesma tela tem campos de
texto onde as setas movem o cursor. O `Ctrl` desfaz a colisao e mantem o
comportamento das setas igual ao do `add_entry` e da busca. O rodape do prototipo
mostra `Abortar: <Esc> | Pular: <Right> | Voltar: <Left> | Sugestoes: "+" (up) "-"
(down) | Ajuda: "?"`; a aceitacao por `Enter` nao aparece la porque e implicita.

`?` para ajuda ainda nao tem desenho. Fica para a fatia que construir a esteira.

## 8. Estrategia de testes (TDD)

Ordem vermelho -> verde por suite.

| Suite | Testes |
|---|---|
| `tea_transitions` | `ConfirmEntry` empilha em `pending` e devolve `None`; conflito segue bloqueando sem empilhar; campo vazio segue bloqueando sem empilhar; Salvar insere tudo, limpa `pending`, emite `SaveDictionary` e volta ao `AddMenu`; Voltar a Editar tira do `pending`, recarrega esteno e palavra nos campos **e preserva a `category`**; Cancelar limpa `pending` sem emitir efeito; `Esc` equivale a Cancelar; navegacao do menu circula nas duas pontas |
| `input_mapping` | `Esc` em `ReviewingBatch` mapeia `Cancel`; `Enter` mapeia `MenuActivate`; setas e `j`/`k` mapeiam `MenuUp`/`MenuDown`; `q` mapeia `None`, nao `Quit` |
| `ui_widgets` | lista as entradas pendentes com `quote`; cabecalho no singular e no plural; cabecalho mostra o caminho do dicionario; os tres itens com a selecao marcada; linha de instrucoes presente |

**Testes existentes que viram caracterizacao do comportamento novo**, reescritos e
nao deletados: `tea_transitions` afirma hoje que `ConfirmEntry` sem conflito emite
`Some(SaveDictionary)`. Passa a afirmar que emite `None` e empilha, e um teste novo
afirma que quem emite o efeito e o Salvar.

O invariante que importa, **nada e escrito sem confirmacao explicita**, fica travado
por dois testes: `ConfirmEntry` nao emite efeito, e Cancelar nao emite efeito.

## 9. Dependencias novas

Nenhuma.

## 10. Impacto no codigo existente

| Arquivo | Mudanca |
|---|---|
| `src/app/model.rs` | `ReviewingBatch` em `AppFlow`, `pending` em `Model` |
| `src/app/update.rs` | `ConfirmEntry` empilha; ramos de `ReviewingBatch` em `MenuUp`/`MenuDown`/`MenuActivate`/`Cancel` |
| `src/app/input.rs` | `map_review_key` e ramo novo no `map_key` |
| `src/ui/screens/review_batch.rs` | Novo |
| `src/ui/screens/mod.rs` | Exporta `review_batch` |
| `src/ui/view.rs` | Ramo de `ReviewingBatch` |
