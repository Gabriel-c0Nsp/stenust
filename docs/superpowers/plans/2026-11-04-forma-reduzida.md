# Forma Reduzida do Esteno Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a tela de busca exibe e busca o esteno na forma canônica ou na reduzida, uma por vez. A forma padrão vem de `busca_forma_reduzida` no `config.toml`, e `Tab` alterna a forma durante a execução.

**Architecture:** o domínio ganha `reduce` (redução toque a toque sobre o `parse_stroke` que já existe) e o enum `StenoForm`. A busca recebe a forma ativa. O `Model` guarda a forma da execução, iniciada pela config em `main`, e a mensagem `ToggleStenoForm` alterna essa forma e recalcula os resultados. A `ResultList` e a linha de dica da busca leem a forma do `Model`.

**Tech Stack:** Rust 2024, ratatui 0.30, crossterm 0.29, serde/toml.

**Spec:** `docs/superpowers/specs/2026-11-04-forma-reduzida-design.md`

## Global Constraints

- Todos os comandos `cargo` rodam de dentro de `stenust/` (diretório do pacote).
- Antes de cada commit: rodar `cargo fmt` (os blocos de teste deste plano estão compactados e serão reformatados), depois `cargo clippy --all-targets -- -D warnings` e `cargo test`, todos verdes.
- Evitar comentários. Usar nomes claros e funções curtas. Nada de comentário sobre a tarefa ou a branch.
- Commits em Conventional Commits, em inglês, como o histórico. Sem `Co-Authored-By`, sem `Claude-Session`, sem rodapé "Generated with Claude Code".
- Adicionar arquivos por caminho no `git add`. Nunca usar `git add -A` ou `git add .`.
- Chave de config exata: `busca_forma_reduzida` (booleano, raiz do TOML, ausente = `false`).
- Textos exatos da dica:
  - `Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (desligada)`
  - `Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (ligada)`
- A forma reduzida aparece só na tela de busca. Nenhuma tela da esteira muda.
- A forma reduzida nunca chega ao `Dictionary` nem ao caminho de escrita (RF-04.5).

## Review Focus

1. Dicionário escrito à mão com toque fora do padrão (minúsculas, `#`, dígitos, letra fora do layout, tecla repetida, toque sem hífen com teclas da direita como `TPBG`): o toque aparece igual, sem panic e sem redução pela metade. Teste na Task 1 (`leaves_strokes_outside_the_layout_untouched`).
2. Consulta digitada em minúsculas na forma reduzida (`prams`): encontra `PRABGS`, como a busca canônica já ignora caixa. Teste na Task 3.
3. Consulta que atravessa toques na forma reduzida (`KI/RI`): encontra `KEU/REU`. Teste na Task 3.
4. Alternar a forma depois de rolar a lista: a rolagem volta ao topo e não aponta para além dos novos resultados. Teste na Task 4.
5. Terminal estreito: a dica nova é mais longa que a antiga. A tela de busca renderiza em 40x10 sem panic. Teste na Task 5.

---

### Task 1: Redução do esteno no domínio

**Files:**
- Modify: `src/domain/steno.rs`
- Test: `tests/steno_representation.rs` (reescrever o arquivo inteiro; os três testes `#[ignore]` atuais saem)

**Interfaces:**
- Produces:
  - `pub fn reduce(steno: &str) -> String` em `domain::steno`.
  - `Steno::reduced(&self) -> String` passa a delegar para `reduce`.
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum StenoForm { #[default] Canonical, Reduced }` em `domain::steno`.
  - `StenoForm::toggled(self) -> StenoForm`.
  - `StenoForm::display(self, steno: &str) -> std::borrow::Cow<'_, str>`: `Canonical` devolve a string emprestada, `Reduced` devolve `reduce(steno)`.

- [ ] **Step 1: Escrever os testes que falham**

```rust
use stenust::domain::steno::{Steno, StenoForm, reduce};

fn assert_reduces(cases: &[(&str, &str)]) {
    for (canonical, reduced) in cases {
        assert_eq!(reduce(canonical), *reduced, "reduce({canonical:?})");
    }
}

#[test]
fn steno_exposes_each_form() {
    let steno = Steno::new("KEU");
    assert_eq!(steno.canonical(), "KEU");
    assert_eq!(steno.reduced(), "KI");
}

#[test]
fn steno_form_defaults_to_canonical_and_toggles() {
    assert_eq!(StenoForm::default(), StenoForm::Canonical);
    assert_eq!(StenoForm::Canonical.toggled(), StenoForm::Reduced);
    assert_eq!(StenoForm::Reduced.toggled(), StenoForm::Canonical);
}

#[test]
fn steno_form_displays_the_steno_in_its_form() {
    assert_eq!(StenoForm::Canonical.display("PRABGS"), "PRABGS");
    assert_eq!(StenoForm::Reduced.display("PRABGS"), "PRAMS");
}

#[test]
fn reduces_each_left_bank_chord() {
    assert_reduces(&[
        ("FPLRA", "JA"), ("KTFPA", "GA"), ("SLRA", "XA"), ("KTA", "DA"), ("TPA", "BA"),
        ("FPA", "MA"), ("LRA", "NA"), ("TFA", "VA"), ("SKA", "CA"),
    ]);
}

#[test]
fn applies_left_chords_by_priority_and_keeps_leftover_keys_in_place() {
    assert_reduces(&[("SKTA", "SDA"), ("KTFPLRA", "DJA"), ("KTRA", "DRA"), ("TPLA", "BLA")]);
}

#[test]
fn reduces_each_right_bank_chord() {
    assert_reduces(&[
        ("ARWBP", "AX"), ("ABPGH", "AJ"), ("ABP", "AN"), ("ABG", "AM"),
        ("AGH", "AL"), ("APH", "AK"), ("AW", "AF"),
    ]);
}

#[test]
fn applies_right_chords_by_priority() {
    assert_reduces(&[("ARWBPGH", "AXL"), ("AWBP", "AFN"), ("ABPG", "ANG"), ("AWP", "AFP"), ("APHT", "AKT")]);
}

#[test]
fn reduces_vowel_groups_without_asterisk() {
    assert_reduces(&[
        ("KAOEU", "KUI"), ("KAOE", "KEI"), ("KAEU", "KAI"), ("KOEU", "KOI"), ("KEU", "KI"),
        ("KAO", "KAO"), ("KOU", "KOU"), ("KAE", "KAE"),
    ]);
}

#[test]
fn keeps_the_asterisk_and_only_turns_eu_into_i() {
    assert_reduces(&[
        ("*EU", "*I"), ("KA*EU", "KA*I"), ("KO*EU", "KO*I"), ("KAO*EU", "KAO*I"),
        ("KAO*E", "KAO*E"), ("KO*U", "KO*U"),
    ]);
}

#[test]
fn keeps_the_hyphen_rule_of_the_layout() {
    assert_reduces(&[("-BG", "-M"), ("TP-BG", "B-M"), ("ST-S", "ST-S")]);
}

#[test]
fn reduces_the_apostila_examples() {
    assert_reduces(&[
        ("PRABGS", "PRAMS"), ("KTLRAOEPH", "DNEIK"), ("KFPUBP", "KMUN"), ("AWBP", "AFN"),
        ("KAOBPT", "KAONT"), ("LRAEUGHS", "NAILS"), ("TAEUPHS", "TAIKS"), ("RAOEUP", "RUIP"),
        ("FRA*BPG", "FRA*NG"), ("SKTUW", "SDUF"),
    ]);
}

#[test]
fn reduces_each_stroke_separately() {
    assert_reduces(&[("KEU/REU", "KI/RI"), ("-R/*EU", "-R/*I"), ("-R/O*U", "-R/O*U"), ("KEU/#S", "KI/#S")]);
}

#[test]
fn leaves_strokes_outside_the_layout_untouched() {
    assert_reduces(&[
        ("#KEU", "#KEU"), ("12", "12"), ("keu", "keu"), ("TPBG", "TPBG"),
        ("KXEU", "KXEU"), ("KKEU", "KKEU"),
    ]);
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test steno_representation`
Expected: erro de compilação (`reduce` e `StenoForm` não existem).

- [ ] **Step 3: Implementar `reduce`, `StenoForm` e `Steno::reduced` em `src/domain/steno.rs`**

Tabelas da spec (4.2 e 4.3), na ordem de prioridade:

```rust
const LEFT_CHORDS: [(&str, char); 9] = [
    ("FPLR", 'J'), ("KTFP", 'G'), ("SLR", 'X'), ("KT", 'D'), ("TP", 'B'),
    ("FP", 'M'), ("LR", 'N'), ("TF", 'V'), ("SK", 'C'),
];
const RIGHT_CHORDS: [(&str, char); 7] = [
    ("RWBP", 'X'), ("BPGH", 'J'), ("BP", 'N'), ("BG", 'M'), ("GH", 'L'), ("PH", 'K'), ("W", 'F'),
];
```

Abordagem:
- `reduce` divide em `/`, reduz cada toque e junta com `/`.
- Cada toque passa por `parse_stroke`. O toque fica igual à entrada quando algum destes casos acontece:
  - uma tecla do banco esquerdo não está em `LEFT`;
  - uma tecla do banco direito não está em `RIGHT`;
  - um banco tem tecla repetida;
  - o toque tem caractere fora de `S K T F P L R A O * E U W B G H D Z -`. Isso cobre `#`, dígitos e minúsculas.
- Cada banco é reduzido assim:
  - percorre os acordes na ordem da tabela;
  - um acorde se aplica quando todas as suas teclas ainda estão livres;
  - a letra ocupa o índice da primeira tecla do acorde na ordem do banco, e as teclas que sobram mantêm o índice delas;
  - o resultado é ordenado por índice e concatenado.
- O bloco de vogais:
  - com `*`: escreve `A`, `O` e `*`, depois `I` se `E` e `U` estiverem presentes, senão `E` e `U` como estão;
  - sem `*`: `AOEU`→`UI`, `AOE`→`EI`, `AEU`→`AI`, `OEU`→`OI`, `EU`→`I`; qualquer outro bloco fica cru.
- O hífen segue a regra de `Stroke::render`: só aparece quando o toque não tem vogal nem `*` e tem teclas à direita.

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test --test steno_representation && cargo test --test steno_canonical`
Expected: todos PASS.

- [ ] **Step 5: Commit**

```bash
git add src/domain/steno.rs tests/steno_representation.rs
git commit -m "feat(steno): derive the reduced steno form"
```

---

### Task 2: Chave `busca_forma_reduzida` na configuração

**Files:**
- Modify: `src/config.rs`
- Modify: `config.example.toml`
- Test: `tests/config.rs`

**Interfaces:**
- Consumes: `StenoForm` (Task 1).
- Produces:
  - campo `pub busca_forma_reduzida: bool` em `Config`, com `#[serde(default)]`;
  - `Config::search_steno_form(&self) -> StenoForm`: `true` devolve `Reduced`, `false` devolve `Canonical`.

- [ ] **Step 1: Escrever os testes que falham**

```rust
#[test]
fn search_opens_canonical_when_the_reduced_form_key_is_absent() {
    let config = Config::parse("").unwrap();
    assert!(!config.busca_forma_reduzida);
    assert_eq!(config.search_steno_form(), StenoForm::Canonical);
}

#[test]
fn search_opens_reduced_when_configured() {
    let config = Config::parse("busca_forma_reduzida = true").unwrap();
    assert_eq!(config.search_steno_form(), StenoForm::Reduced);
}

#[test]
fn explicit_false_keeps_the_canonical_form() {
    let config = Config::parse("busca_forma_reduzida = false").unwrap();
    assert_eq!(config.search_steno_form(), StenoForm::Canonical);
}

#[test]
fn rejects_a_non_boolean_reduced_form_value() {
    assert!(Config::parse("busca_forma_reduzida = \"sim\"").is_err());
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test config`
Expected: erro de compilação (campo e método não existem).

- [ ] **Step 3: Implementar o campo e `search_steno_form` em `src/config.rs`**

- [ ] **Step 4: Documentar a chave no `config.example.toml`, logo abaixo de `dictionary`**

```toml
# Forma do esteno na busca: true abre na forma reduzida (KEU exibido como KI),
# false ou ausente abre na forma canônica. <Tab> alterna durante a execução.
busca_forma_reduzida = false
```

- [ ] **Step 5: Rodar e ver passar**

Run: `cargo test --test config`
Expected: todos PASS.

- [ ] **Step 6: Commit**

```bash
git add src/config.rs config.example.toml tests/config.rs
git commit -m "feat(config): add busca_forma_reduzida"
```

---

### Task 3: Busca na forma ativa

**Files:**
- Modify: `src/domain/search.rs`
- Modify: `src/app/model.rs` (campo novo no `Model`)
- Modify: `src/app/update.rs:541-552` (`recompute_search`)
- Modify: `src/main.rs:40-44` (montagem do `Model`)
- Test: `tests/search.rs`, `tests/tea_transitions.rs`

**Interfaces:**
- Consumes: `StenoForm` e `StenoForm::display` (Task 1); `Config::search_steno_form` (Task 2).
- Produces:
  - `pub fn search(dictionary: &Dictionary, query: &str, form: StenoForm) -> Vec<usize>`: a comparação do esteno usa `form.display(&entry.steno)`, e a da tradução não muda;
  - campo `pub steno_form: StenoForm` no `Model` (default `Canonical`);
  - `recompute_search` passa `model.steno_form`;
  - `main` monta o `Model` com `steno_form: config.search_steno_form()`.

- [ ] **Step 1: Atualizar as chamadas existentes de `search` em `tests/search.rs` para `search(&dictionary, <query>, StenoForm::Canonical)`, e escrever os testes novos**

```rust
fn reduced_dictionary() -> Dictionary {
    Dictionary::from_pairs([("KEU", "que"), ("KEU/REU", "quiri"), ("PRABGS", "paramos")])
}

#[test]
fn reduced_search_matches_the_reduced_steno() {
    assert_eq!(search(&reduced_dictionary(), "KI", StenoForm::Reduced), vec![0, 1]);
}

#[test]
fn reduced_search_no_longer_matches_the_canonical_keys() {
    assert_eq!(search(&reduced_dictionary(), "KEU", StenoForm::Reduced), Vec::<usize>::new());
}

#[test]
fn canonical_search_still_matches_the_keys() {
    assert_eq!(search(&reduced_dictionary(), "KEU", StenoForm::Canonical), vec![0, 1]);
}

#[test]
fn reduced_search_ignores_case() {
    assert_eq!(search(&reduced_dictionary(), "prams", StenoForm::Reduced), vec![2]);
}

#[test]
fn reduced_search_matches_across_strokes() {
    assert_eq!(search(&reduced_dictionary(), "KI/RI", StenoForm::Reduced), vec![1]);
}

#[test]
fn reduced_search_still_matches_the_translation() {
    assert_eq!(search(&reduced_dictionary(), "paramos", StenoForm::Reduced), vec![2]);
}
```

Em `tests/tea_transitions.rs`:

```rust
#[test]
fn search_filters_in_the_models_steno_form() {
    let model = Model {
        dictionary: Dictionary::from_pairs([("KEU", "que"), ("KAT", "gato")]),
        steno_form: StenoForm::Reduced,
        ..Model::default()
    };
    let model = apply(model, Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('K')));
    let model = apply(model, Message::EditInput(EditOp::Insert('I')));

    assert_eq!(searching_state(&model).results, vec![0]);
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test search --test tea_transitions`
Expected: erro de compilação (`search` com três argumentos e `Model::steno_form` não existem).

- [ ] **Step 3: Implementar a assinatura nova de `search`, o campo do `Model`, a chamada em `recompute_search` e a linha em `main`**

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test`
Expected: todos PASS.

- [ ] **Step 5: Commit**

```bash
git add src/domain/search.rs src/app/model.rs src/app/update.rs src/main.rs tests/search.rs tests/tea_transitions.rs
git commit -m "feat(search): match the steno in the active form"
```

---

### Task 4: Alternância com `Tab`

**Files:**
- Modify: `src/app/message.rs`
- Modify: `src/app/update.rs`
- Modify: `src/app/input.rs` (`map_search_key`)
- Test: `tests/tea_transitions.rs`, `tests/input_mapping.rs`

**Interfaces:**
- Consumes: `Model::steno_form`, `recompute_search` (Task 3); `StenoForm::toggled` (Task 1).
- Produces:
  - variante `Message::ToggleStenoForm`;
  - na busca, a mensagem troca `model.steno_form` por `toggled()` e chama `recompute_search(&mut model, true)`; fora da busca, não faz nada e não emite `Effect`;
  - `map_search_key`: `KeyCode::Tab` gera `Message::ToggleStenoForm`.

- [ ] **Step 1: Escrever os testes que falham**

Em `tests/tea_transitions.rs`:

```rust
fn toggle_model() -> Model {
    Model {
        dictionary: Dictionary::from_pairs([("KEU", "que"), ("KAT", "gato")]),
        ..Model::default()
    }
}

#[test]
fn toggle_switches_the_steno_form_in_search() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Reduced);
    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Canonical);
}

#[test]
fn toggling_recomputes_the_results_for_the_current_query() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::EditInput(EditOp::Insert('K')));
    let model = apply(model, Message::EditInput(EditOp::Insert('I')));
    assert!(searching_state(&model).results.is_empty());

    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(searching_state(&model).results, vec![0]);
}

#[test]
fn toggling_scrolls_back_to_the_top() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ScrollDown);
    assert_eq!(searching_state(&model).scroll, 1);

    let model = apply(model, Message::ToggleStenoForm);
    assert_eq!(searching_state(&model).scroll, 0);
}

#[test]
fn steno_form_survives_leaving_and_reentering_search() {
    let model = apply(toggle_model(), Message::StartSearch);
    let model = apply(model, Message::ToggleStenoForm);
    let model = apply(model, Message::Cancel);
    let model = apply(model, Message::StartSearch);
    assert_eq!(model.steno_form, StenoForm::Reduced);
}

#[test]
fn toggling_outside_search_changes_nothing() {
    let model = apply(toggle_model(), Message::ToggleStenoForm);
    assert_eq!(model.steno_form, StenoForm::Canonical);
    assert_eq!(model.flow, AppFlow::Browsing);
}

#[test]
fn toggling_never_touches_the_dictionary_or_emits_effects() {
    let model = apply(toggle_model(), Message::StartSearch);
    let (model, effect) = update(model, Message::ToggleStenoForm);
    assert!(effect.is_none());
    assert_eq!(model.dictionary.entries()[0].steno, "KEU");
}
```

Em `tests/input_mapping.rs`:

```rust
#[test]
fn tab_toggles_the_steno_form_in_search() {
    let model = searching_model();
    assert_eq!(map_key(&model, key(KeyCode::Tab)), Some(Message::ToggleStenoForm));
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test tea_transitions --test input_mapping`
Expected: erro de compilação (`Message::ToggleStenoForm` não existe).

- [ ] **Step 3: Implementar a variante, o tratamento em `update` e o mapeamento do `Tab`**

- [ ] **Step 4: Rodar e ver passar**

Run: `cargo test`
Expected: todos PASS.

- [ ] **Step 5: Commit**

```bash
git add src/app/message.rs src/app/update.rs src/app/input.rs tests/tea_transitions.rs tests/input_mapping.rs
git commit -m "feat(search): toggle the steno form with Tab"
```

---

### Task 5: Exibição na lista e na dica

**Files:**
- Modify: `src/ui/widgets/result_list.rs`
- Modify: `src/ui/screens/search.rs`
- Test: `tests/ui_widgets.rs`

**Interfaces:**
- Consumes: `StenoForm::display` (Task 1); `Model::steno_form` (Task 3).
- Produces:
  - `ResultList::new(dictionary: &Dictionary, results: &[usize], scroll: usize, form: StenoForm, theme: &Theme)`: a coluna do esteno mostra `quote(&form.display(&entry.steno))`;
  - a tela de busca passa `model.steno_form` e escolhe a dica exata das Global Constraints conforme a forma.

- [ ] **Step 1: Atualizar o helper `render_result_list` para receber `form: StenoForm` (chamadas existentes passam `StenoForm::Canonical`) e escrever os testes que falham**

```rust
#[test]
fn result_list_shows_the_stored_steno_in_the_canonical_form() {
    let dictionary = Dictionary::from_pairs([("PRABGS", "paramos")]);
    let rows = render_result_list(&dictionary, &[0], 0, StenoForm::Canonical, 40, 1);
    assert!(rows[0].contains(r#""PRABGS": "paramos""#), "rows = {rows:?}");
}

#[test]
fn result_list_shows_the_reduced_steno_in_the_reduced_form() {
    let dictionary = Dictionary::from_pairs([("PRABGS", "paramos")]);
    let rows = render_result_list(&dictionary, &[0], 0, StenoForm::Reduced, 40, 1);
    assert!(rows[0].contains(r#""PRAMS": "paramos""#), "rows = {rows:?}");
}

#[test]
fn search_hint_says_the_reduced_form_is_off() {
    let model = Model {
        dictionary: Dictionary::from_pairs([("PRABGS", "paramos")]),
        flow: AppFlow::Searching(SearchState { results: vec![0], ..Default::default() }),
        ..Model::default()
    };
    let dump = dump_screen(&model, &Theme::default());
    assert!(dump.contains("Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (desligada)"), "{dump}");
    assert!(dump.contains(r#""PRABGS": "paramos""#), "{dump}");
}

#[test]
fn search_hint_says_the_reduced_form_is_on() {
    let model = Model {
        dictionary: Dictionary::from_pairs([("PRABGS", "paramos")]),
        flow: AppFlow::Searching(SearchState { results: vec![0], ..Default::default() }),
        steno_form: StenoForm::Reduced,
        ..Model::default()
    };
    let dump = dump_screen(&model, &Theme::default());
    assert!(dump.contains("Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (ligada)"), "{dump}");
    assert!(dump.contains(r#""PRAMS": "paramos""#), "{dump}");
}

#[test]
fn search_screen_renders_in_a_narrow_terminal() {
    let model = Model {
        dictionary: Dictionary::from_pairs([("PRABGS", "paramos")]),
        flow: AppFlow::Searching(SearchState { results: vec![0], ..Default::default() }),
        steno_form: StenoForm::Reduced,
        ..Model::default()
    };
    let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::search::render(&model, &Theme::default(), f))
        .unwrap();
}
```

- [ ] **Step 2: Rodar e ver falhar**

Run: `cargo test --test ui_widgets`
Expected: erro de compilação (`ResultList::new` com a assinatura antiga).

- [ ] **Step 3: Implementar a `ResultList` com forma e a dica por forma na tela de busca**

- [ ] **Step 4: Rodar a suíte completa e os gates do CI**

Run: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
Expected: tudo verde.

- [ ] **Step 5: Commit**

```bash
git add src/ui/widgets/result_list.rs src/ui/screens/search.rs tests/ui_widgets.rs
git commit -m "feat(ui): show the search in the active steno form"
```
