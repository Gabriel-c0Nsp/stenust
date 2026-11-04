# Stenust — Documento de Requisitos de Software

**Versão:** 1.0

**Status:** Rascunho

---

## 1. Visão Geral

### 1.1 Descrição do Projeto

Stenust é uma ferramenta de interface textual (TUI) desenvolvida em Rust para construção e gerenciamento de dicionários no formato JSON, voltada ao contexto da Estenotipia. O nome é um acrônimo de *Steno* + *Rust*, refletindo a tecnologia base e o domínio de aplicação.

### 1.2 Motivação

Dicionários estenográficos exigem um processo cuidadoso de inserção de entradas, que inclui a cobertura de flexões verbais, pluralizações, detecção de conflitos e padronização de representações. A ausência de ferramentas especializadas torna esse processo propenso a erros e pouco produtivo. O Stenust visa automatizar e guiar esse fluxo de trabalho de ponta a ponta.

### 1.3 Escopo

A ferramenta abrange:

- Inserção interativa e guiada de entradas em dicionários JSON;
- Geração de sugestões para flexões verbais e pluralizações;
- Detecção e resolução de conflitos em tempo real;
- Busca e filtragem de entradas por esteno ou por tradução, com exibição do esteno na forma canônica ou reduzida.

> **Escopo inicial:** No primeiro escopo do projeto, o suporte é restrito a dicionários compatíveis com o software de estenotipia **Plover**. Todas as operações de leitura e escrita utilizam o formato JSON estruturado aceito pelo Plover (`{"ESTENO": "tradução"}`). Suporte a outros formatos ou ferramentas pode ser considerado em iterações futuras.

---

## 2. Requisitos Funcionais

### RF-01 — Adição de Entrada no Dicionário

| ID | Requisito |
|---|---|
| RF-01.1 | O sistema deve fornecer um campo de entrada de texto para inserção do esteno que representa a palavra desejada, com comportamento semelhante ao de editores modernos de linha de comando. |
| RF-01.2 | O sistema deve exibir opções de categorização da palavra sendo adicionada (verbo, substantivo, adjetivo, etc.). |
| RF-01.3 | Palavras categorizadas como verbos devem passar por um pipeline iterativo de inputs para cobertura de todas as flexões verbais relevantes. |
| RF-01.4 | Todos os tipos de palavras devem receber sugestão automática de pluralização. |
| RF-01.5 | A cada iteração sobre uma flexão verbal, o sistema deve apresentar uma entrada padrão sugerida tanto para o esteno quanto para a palavra, baseada no padrão definido pelo dicionário ativo. |
| RF-01.6 | A cada nova inserção, o sistema deve realizar uma varredura completa do dicionário JSON em busca de conflitos, incluindo as flexões derivadas. |
| RF-01.7 | O usuário deve poder alterar tanto a palavra sugerida quanto o esteno correspondente a qualquer flexão antes de confirmar a inserção. |
| RF-01.8 | O usuário deve poder pular etapas de flexão individualmente por meio de botão ou atalho de teclado dedicado. |
| RF-01.9 | O pipeline de flexões verbais (RF-01.3) deve terminar com uma etapa de substantivação, na qual o usuário registra a palavra substantivada do verbo (ex.: oficiar → ofício). A etapa existe apenas no pipeline de verbos; as demais categorias não a recebem. |
| RF-01.10 | A etapa de substantivação deve poder ser pulada, como as etapas de flexão (RF-01.8). |
| RF-01.11 | O campo da palavra substantivada deve iniciar vazio, sem sugestão. A forma substantivada não segue regra morfológica previsível (ex.: certificar → certidão, aproveitar → proveito), então o usuário a digita do zero. |
| RF-01.12 | O esteno da palavra substantivada deve ser sugerido a partir do radical do verbo, acrescido do `-S` final no mesmo toque e na ordem canônica do layout (ex.: `OIF/AR` → `OIFS`; `SP/ER` → `SP-S`). |
| RF-01.13 | Quando o usuário preencher a palavra substantivada, o sistema deve oferecer em seguida a pluralização dessa palavra e do seu esteno, com o mesmo algoritmo e as mesmas sugestões de RF-01.4. Quando a etapa de substantivação for pulada, não há etapa de plural. |
| RF-01.14 | O esteno sugerido para o plural da palavra substantivada deve terminar em `-SZ`: como o `-S` final já marca a substantivação, o plural o mantém e acrescenta o `-Z` (ex.: `OIFS` → `OIFSZ`, ofício → ofícios; `SP-S` → `SP-SZ`). |
| RF-01.15 | O esteno sugerido para a palavra substantivada e para o seu plural deve passar pela mesma detecção de conflitos das demais etapas do pipeline (RF-01.6, RNF-01), contra o dicionário e contra as entradas já decididas no pipeline. Se o esteno sugerido já estiver mapeado, seja por uma forma do próprio verbo (ex.: uma flexão terminada em -s), seja por outra palavra, o conflito deve ser exibido da mesma forma que nas demais etapas, já a partir da sugestão, mesmo com o campo da palavra ainda vazio. |

---

### RF-02 — Resolução de Conflitos

| ID | Requisito |
|---|---|
| RF-02.1 | A interface de resolução de conflitos deve ser clara, acessível e de fácil operação, mantendo consistência visual com o restante da aplicação. |
| RF-02.2 | Conflitos detectados devem ser sinalizados ao usuário por meio de aviso visual destacado. |
| RF-02.3 | O sistema deve indicar a linha exata do arquivo JSON onde o conflito ocorre. |
| RF-02.4 | O usuário deve ter a opção de alterar a entrada base (esteno ou palavra), reiniciando o fluxo de adição para o item em conflito. |
| RF-02.5 | O usuário deve poder modificar pontualmente a flexão ou o esteno da entrada que gerou o conflito sem reiniciar o processo completo. |
| RF-02.6 | Em sistemas Unix/Linux/macOS, o usuário deve poder abrir o dicionário diretamente no editor definido pela variável de ambiente `$EDITOR`. Em sistemas Windows, o sistema deve exibir instruções para edição manual do arquivo. |
| RF-02.7 | O sistema deve suportar resolução recursiva de conflitos, permitindo que a resolução de um conflito que gere novos conflitos seja tratada de forma aninhada e encadeada. |

---

### RF-03 — Filtragem e Busca no Dicionário

| ID | Requisito |
|---|---|
| RF-03.1 | O sistema deve permitir busca de entradas pelo esteno. |
| RF-03.2 | O sistema deve permitir busca de entradas pela palavra ou tradução. |

---

### RF-04 — Representação de Estenos

| ID | Requisito |
|---|---|
| RF-04.1 | A tela de busca deve exibir o esteno na forma canônica ou na forma reduzida (ex.: substituição de `EU` por `I` conforme convenção adotada), uma forma por vez. As duas formas não aparecem juntas, porque a TUI pode rodar em janelas de terminal pequenas. As demais telas exibem sempre a forma canônica, porque a abreviação da apostila não é totalmente consistente e confundiria a conferência das teclas na esteira. |
| RF-04.3 | A forma de exibição padrão deve ser definida no arquivo de configuração. Quando a opção estiver ausente, o sistema exibe a forma canônica. |
| RF-04.4 | A tela de busca deve oferecer um seletor que alterna entre a forma canônica e a reduzida. A escolha vale só para a execução corrente e não é gravada na configuração: ao iniciar, o sistema volta à forma padrão configurada. |
| RF-04.5 | A forma reduzida existe apenas para exibição. O dicionário sempre grava e lê o esteno na forma canônica. |

---

### RF-05 — Iteração sobre Dicionários Pré-existentes

| ID | Requisito |
|---|---|
| RF-05.1 | O sistema deve suportar a iteração sobre entradas já existentes em dicionários previamente criados sem o auxílio da ferramenta, permitindo que o usuário aplique o fluxo padrão de adição retroativamente. |

---

### RF-06 — Configuração de Padrões de Flexão Verbal

| ID | Requisito |
|---|---|
| RF-06.1 | O sistema deve permitir que o usuário altere os padrões de flexão verbal (ex.: sufixo do infinitivo, terminações de cada tempo/modo) sem necessidade de modificar múltiplos pontos do código. |
| RF-06.2 | Os padrões de flexão devem ser definidos em um único ponto configurável (estrutura de dados centralizada ou arquivo de configuração), de modo que uma alteração se propague automaticamente para todo o pipeline de geração de flexões. |
| RF-06.3 | O sistema deve validar que padrões de flexão configurados são consistentes antes de aplicá-los ao dicionário. |

---

## 3. Requisitos Não Funcionais

| ID | Requisito |
|---|---|
| RNF-01 | A verificação de conflitos deve ser executada de forma incremental e reativa à medida que o usuário digita, sem necessidade de submissão explícita do formulário. |
| RNF-02 | Os resultados de busca e filtragem devem ser atualizados dinamicamente conforme a entrada do usuário evolui, sem latência perceptível. |
| RNF-03 | Todas as inserções no dicionário devem ser realizadas de forma transacional, garantindo que o arquivo JSON permaneça em estado consistente mesmo em caso de interrupção. |
| RNF-04 | O motor de flexão verbal deve ser parametrizável: todos os padrões de conjugação (sufixos, terminações, irregularidades) devem residir em uma estrutura de dados única e isolada do restante da lógica, de modo que alterações de padrão não exijam refatoração do pipeline de geração. |

---

## 4. Arquitetura

### 4.1 Padrão Arquitetural

A aplicação adota a **The Elm Architecture (TEA)**, modelando o sistema como uma Máquina de Estados Finitos (FSM). O fluxo de dados é unidirecional: eventos do usuário produzem mensagens, que atualizam o estado global da aplicação, que por sua vez dispara a re-renderização da interface.

### 4.2 Dependências Principais

| Biblioteca | Finalidade |
|---|---|
| [Ratatui](https://ratatui.rs/) | Motor gráfico principal para renderização da TUI |
| [color-eyre](https://github.com/eyre-rs/eyre/tree/master/color-eyre) | Tratamento e visualização aprimorada de erros em desenvolvimento |

### 4.3 Qualidade de Código

- Cobertura completa por testes unitários e de integração é obrigatória para todos os módulos críticos da aplicação.

---

## 5. Glossário

| Termo | Definição |
|---|---|
| **Esteno** | Sequência de teclas que representa uma palavra ou sílaba no sistema de estenotipia |
| **Flexão verbal** | Variação morfológica de um verbo (tempo, modo, pessoa, número) |
| **Forma reduzida** | Forma de exibição do esteno que simplifica convenções da forma canônica (ex.: `KEU` exibido como `KI`). Não é gravada no dicionário |
| **Palavra substantivada** | Forma nominal derivada de um verbo, escrita com o radical do verbo acrescido do `-S` final (ex.: `OIF/AR` = oficiar, `OIFS` = ofício). O plural termina em `-SZ` (`OIFSZ` = ofícios) |
| **Conflito** | Situação em que um esteno já está mapeado para uma palavra diferente no dicionário |
| **TUI** | *Text User Interface* — interface gráfica operada em terminal |
| **TEA** | *The Elm Architecture* — padrão de arquitetura reativa com estado centralizado |
| **FSM** | *Finite State Machine* — modelo computacional baseado em estados e transições definidos |
