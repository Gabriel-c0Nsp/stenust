use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use stenust::app::input::map_key;
use stenust::app::model::{AddEntryState, AddField, AppFlow, Model, SearchState};
use stenust::app::text_input::TextInput as AppTextInput;
use stenust::app::text_input::TextInput as TextInputState;
use stenust::app::update::update;
use stenust::domain::conflict::detect_conflict;
use stenust::domain::dictionary::Dictionary;
use stenust::domain::entry::WordCategory;
use stenust::domain::steno::StenoForm;
use stenust::ui::theme::Theme;
use stenust::ui::widgets::footer::Footer;
use stenust::ui::widgets::menu::{Menu, MenuItem};
use stenust::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use stenust::ui::widgets::title_banner::TitleBanner;

#[test]
fn default_theme_uses_distinct_styles_per_state() {
    let theme = Theme::default();
    assert_ne!(theme.selected, theme.normal);
    assert_ne!(theme.title, theme.normal);
    assert_ne!(theme.description, theme.selected);
}

#[test]
fn title_banner_renders_art_in_the_title_color() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 10);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(TitleBanner::new(&theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row0: String = (0..80)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().to_string())
        .collect();
    assert!(row0.contains("███████╗"), "row0 = {row0:?}");

    let first_x = (0..80)
        .find(|&x| buf.cell((x, 0)).unwrap().symbol() != " ")
        .expect("expected painted glyphs on row 0");
    assert_eq!(buf.cell((first_x, 0)).unwrap().fg, theme.title.fg.unwrap());
}

#[test]
fn title_banner_rows_share_the_same_left_edge() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 10);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(TitleBanner::new(&theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let left_edge = |y: u16| (0..80).find(|&x| buf.cell((x, y)).unwrap().symbol() != " ");

    let edges: Vec<u16> = (0..TitleBanner::HEIGHT).filter_map(left_edge).collect();
    assert!(!edges.is_empty(), "expected painted glyph rows");
    assert!(
        edges.iter().all(|&x| x == edges[0]),
        "art rows are horizontally sheared: left edges = {edges:?}"
    );
}

#[test]
fn menu_marks_the_selected_item_with_arrow_and_inline_description() {
    let theme = Theme::default();
    let items = vec![
        MenuItem::new(
            "adicionar",
            Some("adicione novas palavras ao dicionário".into()),
        ),
        MenuItem::new("buscar", None),
        MenuItem::new("sair", None),
    ];

    let backend = TestBackend::new(60, 3);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Menu::new(&items, 0, &theme), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row = |y: u16| -> String {
        (0..60)
            .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
            .collect()
    };

    assert!(row(0).starts_with("> adicionar"));
    assert!(row(0).contains("adicione novas palavras ao dicionário"));
    assert!(row(1).starts_with("  buscar"));
    assert!(!row(1).contains("adicione"));
    assert!(row(2).starts_with("  sair"));

    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.selected.fg.unwrap());
}

#[test]
fn footer_shows_star_message_user_and_version() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, None, 0), area);
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    let row: String = (0..80)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().to_string())
        .collect();

    assert!(row.contains("considere deixar uma estrela :)"));
    assert!(row.contains("Gabriel-c0Nsp"));
    assert!(row.contains(&format!("v{}", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn main_menu_screen_shows_title_menu_and_footer() {
    let model = Model::default();
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::main_menu::render(&model, &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");

    assert!(dump.contains("███████╗"), "missing title art");
    assert!(dump.contains("> adicionar"), "missing selected menu item");
    assert!(
        dump.contains("adicione novas palavras ao dicionário"),
        "missing description"
    );
    assert!(dump.contains("Gabriel-c0Nsp"), "missing footer");
}

#[test]
fn main_menu_item_count_matches_reducer_menu_length() {
    assert_eq!(
        stenust::ui::screens::main_menu::menu_items().len(),
        stenust::app::update::MENU_LEN
    );
}

#[test]
fn text_input_border_color_reflects_visual_state() {
    let theme = Theme::default();
    let state = TextInputState::new("hi");
    let backend = TestBackend::new(20, 3);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(
                TextInput::new(&state, "esteno", InputVisual::Conflict, &theme),
                area,
            );
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.conflict.fg.unwrap());
    let row1: String = (0..20)
        .map(|x| buf.cell((x, 1)).unwrap().symbol().to_string())
        .collect();
    assert!(row1.contains("hi"));
}

#[test]
fn cursor_position_clamps_to_the_input_box_when_the_query_overflows() {
    let state = TextInputState::new("a".repeat(29));
    let area = Rect::new(0, 0, 30, 3);

    let (cx, cy) = cursor_position(area, &state);

    assert!(
        cx < area.x + area.width,
        "cursor x {cx} escaped the input box (area x={}, width={})",
        area.x,
        area.width
    );
    assert_eq!(cx, area.x + area.width.saturating_sub(2));
    assert_eq!(cy, area.y + 1);
}

#[test]
fn add_menu_screen_shows_category_options() {
    let model = Model {
        flow: AppFlow::AddMenu { selection: 0 },
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_menu::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(dump.contains("> verbo"));
    assert!(dump.contains("adicione incrementalmente flexões verbais"));
    assert!(dump.contains("substantivo"));
}

#[test]
fn add_menu_item_count_matches_reducer_length() {
    assert_eq!(
        stenust::ui::screens::add_menu::menu_items().len(),
        stenust::app::update::ADD_MENU_LEN
    );
}

#[test]
fn add_entry_shows_reactive_conflict() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");
    let conflicts = detect_conflict(&dictionary, "KAT", "")
        .into_iter()
        .collect::<Vec<_>>();
    let model = Model {
        dictionary,
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("KAT"),
            ..Default::default()
        }),
        conflicts,
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_entry::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(dump.contains("esteno"));
    assert!(dump.contains("palavra"));
    assert!(dump.contains("(conflitando...)"));
    assert!(dump.contains("gato"));
}

#[test]
fn add_entry_without_conflict_has_no_warning() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("KAT"),
            translation: AppTextInput::new("gato"),
            focused: AddField::Steno,
            ..Default::default()
        }),
        ..Model::default()
    };
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::add_entry::render(&model, &theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let dump: String = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!dump.contains("conflitando"));
}

fn dump_screen(model: &Model, theme: &Theme) -> String {
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::search::render(model, theme, f))
        .unwrap();
    let buf = terminal.backend().buffer();
    (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn search_screen_shows_plural_count_hint_and_no_title_banner() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);
    let model = Model {
        dictionary,
        flow: AppFlow::Searching(SearchState {
            results: vec![0, 1],
            ..Default::default()
        }),
        ..Model::default()
    };
    let theme = Theme::default();

    let dump = dump_screen(&model, &theme);

    assert!(
        dump.contains("2 resultados"),
        "missing plural count line: {dump}"
    );
    assert!(
        dump.contains("Voltar: <Esc>   Rolar: <setas>"),
        "missing hint line: {dump}"
    );
    assert!(
        !dump.contains("███████╗"),
        "search screen must not render the title banner: {dump}"
    );
}

#[test]
fn search_screen_uses_the_singular_count_for_one_result() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);
    let model = Model {
        dictionary,
        flow: AppFlow::Searching(SearchState {
            results: vec![0],
            ..Default::default()
        }),
        ..Model::default()
    };
    let theme = Theme::default();

    let dump = dump_screen(&model, &theme);

    assert!(dump.contains("1 resultado"), "missing count line: {dump}");
    assert!(
        !dump.contains("1 resultados"),
        "unexpected plural for a single result: {dump}"
    );
}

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

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        dump.contains("main.json"),
        "footer is missing the active dictionary: {dump}"
    );
    assert!(
        dump.contains("4213 entradas"),
        "footer is missing the entry count: {dump}"
    );
    assert!(
        dump.contains("Gabriel-c0Nsp"),
        "footer lost its right-hand side: {dump}"
    );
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

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(dump.contains("Gabriel-c0Nsp"));
    assert!(
        !dump.contains("entradas"),
        "no dictionary means no count: {dump}"
    );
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

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        dump.contains("1 entrada"),
        "expected the singular form: {dump}"
    );
    assert!(!dump.contains("1 entradas"), "unexpected plural: {dump}");
}

#[test]
fn footer_shows_zero_entries_for_an_active_dictionary_with_no_entries() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");
    let path = std::path::PathBuf::from("/tmp/main.json");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, Some(path.as_path()), 0), area);
        })
        .expect("draw");

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        dump.contains("main.json"),
        "footer is missing the active dictionary: {dump}"
    );
    assert!(
        dump.contains("0 entradas"),
        "footer must expose a zero count for a typo'd path: {dump}"
    );
}

#[test]
fn footer_keeps_the_entry_count_when_the_path_is_too_long_to_fit() {
    let theme = Theme::default();
    let backend = TestBackend::new(20, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");
    let path = std::path::PathBuf::from("/home/user/plover/dicionario-principal.json");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, Some(path.as_path()), 4213), area);
        })
        .expect("draw");

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        dump.contains("4213 entradas"),
        "the count must survive truncation, it is what exposes a wrong path: {dump}"
    );
}

#[test]
fn footer_wraps_the_author_in_a_terminal_hyperlink() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, None, 0), area);
        })
        .expect("draw");

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();

    assert!(
        dump.contains("\x1b]8;;https://github.com/Gabriel-c0Nsp/stenust\x07"),
        "footer must open an OSC 8 hyperlink on the author"
    );
    assert!(
        dump.contains("\x1b]8;;\x07"),
        "footer must close the OSC 8 hyperlink"
    );
    assert!(
        dump.contains("Gabriel-c0Nsp"),
        "the visible author text must survive the escape sequences"
    );
}

#[test]
fn footer_skips_the_hyperlink_when_the_credits_do_not_fit() {
    let theme = Theme::default();
    let backend = TestBackend::new(20, 1);
    let mut terminal = Terminal::new(backend).expect("terminal");

    terminal
        .draw(|f| {
            let area = f.area();
            f.render_widget(Footer::new(&theme, None, 0), area);
        })
        .expect("draw");

    let dump = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();

    assert!(
        !dump.contains("\x1b]8;;"),
        "a truncated credits line must not emit a half-written hyperlink: {dump:?}"
    );
}

fn render_result_list(
    dictionary: &Dictionary,
    results: &[usize],
    scroll: usize,
    form: StenoForm,
    width: u16,
    height: u16,
) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            f.render_widget(
                stenust::ui::widgets::result_list::ResultList::new(
                    dictionary, results, scroll, form, &theme,
                ),
                f.area(),
            );
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

#[test]
fn result_list_renders_entries_in_json_style_without_a_trailing_comma() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 0, StenoForm::Canonical, 40, 2);

    assert!(rows[0].contains(r#""KAT": "gato""#), "rows = {rows:?}");
    assert!(rows[0].ends_with(r#""gato""#), "rows = {rows:?}");
    assert!(rows[1].contains(r#""KATS": "gatos""#), "rows = {rows:?}");
}

#[test]
fn result_list_numbers_rows_from_the_second_file_line() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 0, StenoForm::Canonical, 40, 2);

    assert!(rows[0].trim_start().starts_with("2 "), "rows = {rows:?}");
    assert!(rows[1].trim_start().starts_with("3 "), "rows = {rows:?}");
}

#[test]
fn result_list_skips_the_scrolled_rows() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos")]);

    let rows = render_result_list(&dictionary, &[0, 1], 1, StenoForm::Canonical, 40, 2);

    assert!(rows[0].contains(r#""KATS""#), "rows = {rows:?}");
    assert!(rows[1].is_empty(), "rows = {rows:?}");
}

#[test]
fn result_list_renders_only_the_filtered_indices() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KATS", "gatos"), ("KAU", "cao")]);

    let rows = render_result_list(&dictionary, &[2], 0, StenoForm::Canonical, 40, 2);

    assert!(rows[0].contains(r#""KAU": "cao""#), "rows = {rows:?}");
    assert!(rows[0].trim_start().starts_with("4 "), "rows = {rows:?}");
}

#[test]
fn result_list_escapes_quotes_inside_the_value() {
    let dictionary = Dictionary::from_pairs([("KWOT", "\"cita\"")]);

    let rows = render_result_list(&dictionary, &[0], 0, StenoForm::Canonical, 40, 1);

    assert!(rows[0].contains(r#""\"cita\"""#), "rows = {rows:?}");
}

#[test]
fn result_list_reports_an_empty_result_set() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato")]);

    let rows = render_result_list(&dictionary, &[], 0, StenoForm::Canonical, 40, 1);

    assert_eq!(rows[0], "nenhum resultado");
}

fn render_review_screen(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::review_batch::render(model, &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

fn review_model(pending: Vec<stenust::domain::entry::Entry>) -> Model {
    Model {
        pending,
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Model::default()
    }
}

#[test]
fn review_screen_lists_the_pending_entries_and_the_actions() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let rows = render_review_screen(&model, 70, 14);
    let screen = rows.join("\n");

    assert!(screen.contains(r#""KAT": "gato""#), "screen = {screen:?}");
    assert!(screen.contains("salvar"), "screen = {screen:?}");
    assert!(screen.contains("voltar a editar"), "screen = {screen:?}");
    assert!(screen.contains("cancelar"), "screen = {screen:?}");
}

#[test]
fn review_screen_header_uses_the_singular_for_one_entry() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("1 entrada a salvar"), "screen = {screen:?}");
    assert!(!screen.contains("1 entradas"), "screen = {screen:?}");
}

#[test]
fn review_screen_header_uses_the_plural_for_several_entries() {
    let model = review_model(vec![
        stenust::domain::entry::Entry::new("KAT", "gato"),
        stenust::domain::entry::Entry::new("KATS", "gatos"),
    ]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(
        screen.contains("2 entradas a salvar"),
        "screen = {screen:?}"
    );
}

#[test]
fn review_screen_names_the_target_dictionary() {
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.dictionary = Dictionary::open(std::path::Path::new("alvo.json")).unwrap();

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("alvo.json"), "screen = {screen:?}");
}

#[test]
fn review_screen_marks_the_selected_action() {
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.flow = AppFlow::ReviewingBatch {
        selection: 1,
        category: None,
        scroll: 0,
        verb_raiz: None,
    };

    let rows = render_review_screen(&model, 70, 14);
    let marked: Vec<&String> = rows
        .iter()
        .filter(|row| row.trim_start().starts_with('>'))
        .collect();

    assert_eq!(marked.len(), 1, "rows = {rows:?}");
    assert!(marked[0].contains("voltar a editar"), "rows = {rows:?}");
}

#[test]
fn review_screen_shows_the_navigation_hint() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(screen.contains("<Esc>"), "screen = {screen:?}");
    assert!(screen.contains("<Enter>"), "screen = {screen:?}");
}

#[test]
fn review_screen_has_no_title_banner() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(!screen.contains("███████╗"), "screen = {screen:?}");
}

#[test]
fn review_batch_marks_overflow_for_a_large_batch() {
    use stenust::domain::entry::Entry;
    use stenust::ui::screens::review_batch;
    let pending: Vec<Entry> = (0..20)
        .map(|i| Entry::new(format!("-R{i}"), format!("p{i}")))
        .collect();
    let model = Model {
        pending,
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Default::default()
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 15)).unwrap();
    terminal
        .draw(|f| review_batch::render(&model, &Theme::default(), f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..15 {
        for x in 0..80 {
            text.push_str(buf.cell((x, y)).unwrap().symbol());
        }
    }
    assert!(
        text.contains("entradas (PgUp/PgDn)"),
        "faltou o indicador de overflow:\n{text}"
    );
}

#[test]
fn review_batch_shows_every_entry_when_the_batch_exactly_fits() {
    use stenust::domain::entry::Entry;
    use stenust::ui::screens::review_batch;
    let pending: Vec<Entry> = (0..4)
        .map(|i| Entry::new(format!("-R{i}"), format!("p{i}")))
        .collect();
    let model = Model {
        pending,
        flow: AppFlow::ReviewingBatch {
            selection: 0,
            category: None,
            scroll: 0,
            verb_raiz: None,
        },
        ..Default::default()
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
    terminal
        .draw(|f| review_batch::render(&model, &Theme::default(), f))
        .unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..12 {
        for x in 0..80 {
            text.push_str(buf.cell((x, y)).unwrap().symbol());
        }
    }
    for i in 0..4 {
        assert!(
            text.contains(&format!("\"-R{i}\": \"p{i}\"")),
            "faltou a entrada {i}:\n{text}"
        );
    }
    assert!(
        !text.contains("entradas (PgUp/PgDn)"),
        "indicador espurio quando o lote cabe exatamente:\n{text}"
    );
}

#[test]
fn review_menu_item_count_matches_reducer_menu_length() {
    assert_eq!(
        stenust::ui::screens::review_batch::menu_items().len(),
        stenust::app::update::REVIEW_MENU_LEN
    );
}

#[test]
fn review_screen_header_renders_without_a_dictionary_path() {
    let model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);

    let screen = render_review_screen(&model, 70, 14).join("\n");

    assert!(
        screen.contains("1 entrada a salvar:"),
        "screen = {screen:?}"
    );
}

#[test]
fn review_screen_header_keeps_the_filename_visible_at_narrow_widths() {
    let long_path =
        std::path::Path::new("/home/gabriel/.local/share/plover/plover/portugues-brasileiro.json");
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.dictionary = Dictionary::open(long_path).unwrap();

    for width in [80u16, 60u16] {
        let screen = render_review_screen(&model, width, 14).join("\n");
        assert!(
            screen.contains("portugues-brasileiro.json"),
            "width {width}: filename was truncated, screen = {screen:?}"
        );
    }
}

#[test]
fn review_screen_header_abbreviates_the_home_directory_to_tilde() {
    let home = dirs::home_dir().expect("home dir");
    let path = home.join("plover").join("main.json");
    let mut model = review_model(vec![stenust::domain::entry::Entry::new("KAT", "gato")]);
    model.dictionary = Dictionary::open(&path).unwrap();

    let screen = render_review_screen(&model, 80, 14).join("\n");

    assert!(screen.contains('~'), "screen = {screen:?}");
    assert!(
        !screen.contains(&home.display().to_string()),
        "expanded home prefix leaked into the header: screen = {screen:?}"
    );
}

fn render_suggestion_column(
    candidates: &[String],
    selected: Option<usize>,
    focused: bool,
    width: u16,
    height: u16,
) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            f.render_widget(
                stenust::ui::widgets::suggestion_column::SuggestionColumn::new(
                    candidates, selected, focused, &theme,
                ),
                f.area(),
            );
        })
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

#[test]
fn a_focused_column_marks_the_selected_candidate() {
    let candidates = vec!["cidadões".to_string(), "cidadãos".to_string()];

    let rows = render_suggestion_column(&candidates, Some(1), true, 30, 5);

    let marked: Vec<&String> = rows
        .iter()
        .filter(|row| row.trim_start().starts_with('>'))
        .collect();
    assert_eq!(marked.len(), 1, "rows = {rows:?}");
    assert!(marked[0].contains("cidadãos"), "rows = {rows:?}");
}

#[test]
fn an_unfocused_column_marks_nothing() {
    let candidates = vec!["cidadões".to_string(), "cidadãos".to_string()];

    let rows = render_suggestion_column(&candidates, Some(1), false, 30, 5);

    assert!(
        rows.iter().all(|row| !row.trim_start().starts_with('>')),
        "an unfocused column must not show a cursor: {rows:?}"
    );
    assert!(
        rows.iter().any(|row| row.contains("cidadãos")),
        "it still lists its candidates: {rows:?}"
    );
}

#[test]
fn an_empty_column_renders_nothing() {
    let rows = render_suggestion_column(&[], None, true, 30, 5);

    assert!(
        rows.iter().all(|row| row.is_empty()),
        "with no header left to draw, a column with no candidates has nothing to render: rows = {rows:?}"
    );
}

fn feminine_model() -> Model {
    Model {
        flow: AppFlow::SuggestingFeminine(stenust::app::model::FeminineState {
            steno: AppTextInput::new("KTR*"),
            translation: AppTextInput::new("Doutora"),
            focused: AddField::Steno,
            base: ("KTR".to_string(), "Doutor".to_string()),
        }),
        ..Model::default()
    }
}

#[test]
fn feminine_screen_shows_the_fields_anchored_to_the_bottom() {
    let theme = Theme::default();
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::feminine_step::render(&feminine_model(), &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    let rows: Vec<String> = (0..24)
        .map(|y| {
            (0..80)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect();
    let screen = rows.join("\n");

    assert!(screen.contains("feminino"), "screen = {screen:?}");
    assert!(screen.contains("Doutora"), "screen = {screen:?}");
    assert!(screen.contains("esteno"), "screen = {screen:?}");
    assert!(screen.contains("palavra"), "screen = {screen:?}");

    let field_row = rows
        .iter()
        .position(|r| r.contains("Doutora"))
        .expect("the palavra field must render");
    assert!(
        field_row >= 18,
        "fields must sit near the bottom, got row {field_row}: {rows:?}"
    );
}

fn plural_screen_rows(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::plural_step::render(model, &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

fn plural_model() -> Model {
    Model {
        flow: AppFlow::SuggestingPlural(stenust::app::model::PluralState {
            steno: AppTextInput::new("KATS"),
            translation: AppTextInput::new("gatos"),
            steno_candidates: vec!["KATS".to_string()],
            word_candidates: vec!["gatos".to_string()],
            steno_index: 0,
            word_index: 0,
            focused: AddField::Steno,
            category: None,
            base: (String::new(), String::new()),
            next_singular: None,
        }),
        ..Model::default()
    }
}

#[test]
fn plural_screen_shows_both_columns_and_both_fields() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(screen.contains("KATS"), "screen = {screen:?}");
    assert!(screen.contains("gatos"), "screen = {screen:?}");
    assert!(screen.contains("esteno"), "screen = {screen:?}");
    assert!(screen.contains("palavra"), "screen = {screen:?}");
}

#[test]
fn plural_screen_labels_the_step() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(screen.contains("pluraliza"), "screen = {screen:?}");
}

#[test]
fn plural_screen_shows_the_conflict_warning() {
    let mut model = plural_model();
    model.conflicts = vec![stenust::domain::conflict::Conflict {
        steno: "KATS".to_string(),
        existing_translation: "gatas".to_string(),
        new_translation: "gatos".to_string(),
        line: 42,
    }];

    let screen = plural_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("gatas"), "screen = {screen:?}");
}

#[test]
fn plural_screen_does_not_promise_a_help_key() {
    let screen = plural_screen_rows(&plural_model(), 80, 24).join("\n");

    assert!(
        !screen.contains("Ajuda"),
        "help has no design yet, so the hint must not advertise it: {screen:?}"
    );
}

#[test]
fn plural_screen_hint_fits_80_columns_and_mentions_the_accept_key() {
    let rows = plural_screen_rows(&plural_model(), 80, 24);
    let hint_row = &rows[23];

    assert_eq!(
        hint_row,
        "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestões: Ctrl+↑/↓ Abortar: <Esc>",
        "hint must render intact at 80 columns, not truncated: rows = {rows:?}"
    );
}

#[test]
fn plural_screen_shows_no_marker_when_the_field_matches_no_candidate() {
    let mut model = plural_model();
    if let AppFlow::SuggestingPlural(state) = &mut model.flow {
        state.steno_candidates = vec!["KATS".to_string(), "KATSZ".to_string()];
        state.steno = AppTextInput::new("KATSX");
        state.focused = AddField::Steno;
    }

    let rows = plural_screen_rows(&model, 80, 24);

    assert!(
        rows.iter().all(|row| !row.trim_start().starts_with('>')),
        "field text matches none of the candidates, so no row should show a cursor: rows = {rows:?}"
    );
}

#[test]
fn plural_screen_shows_one_marker_when_the_field_matches_a_candidate() {
    let mut model = plural_model();
    if let AppFlow::SuggestingPlural(state) = &mut model.flow {
        state.word_candidates = vec!["gatos".to_string(), "gatas".to_string()];
        state.translation = AppTextInput::new("gatas");
        state.focused = AddField::Translation;
    }

    let rows = plural_screen_rows(&model, 80, 24);

    let marked: Vec<&String> = rows
        .iter()
        .filter(|row| row.trim_start().starts_with('>'))
        .collect();
    assert_eq!(marked.len(), 1, "rows = {rows:?}");
    assert!(marked[0].contains("gatas"), "rows = {rows:?}");
}

fn conjugation_screen_rows(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = Theme::default();
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::conjugation_step::render(model, &theme, f))
        .unwrap();

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf.cell((x, y)).unwrap().symbol().to_string())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

fn conjugation_model(words: &[&str]) -> Model {
    let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
    Model {
        flow: AppFlow::ConjugatingVerb(stenust::app::model::ConjugationState {
            flexoes: vec![stenust::domain::conjugation::Flexao {
                slot: "gerundio".to_string(),
                words: words.clone(),
                steno: "-R/*D".to_string(),
            }],
            index: 0,
            decided: Vec::new(),
            steno: AppTextInput::new("-R/*D"),
            translation: AppTextInput::new(words[0].clone()),
            word_candidates: words,
            word_index: 0,
            focused: AddField::Translation,
            raiz_word: "reclamo".to_string(),
            raiz_steno: "-R".to_string(),
        }),
        ..Model::default()
    }
}

#[test]
fn conjugation_screen_lists_the_gerundio_candidates() {
    let model = conjugation_model(&["reclamando", "reclamendo", "reclamindo"]);
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("reclamendo"), "screen = {screen:?}");
    assert!(screen.contains("reclamindo"), "screen = {screen:?}");
    assert!(
        screen.contains("Sugestões: Ctrl+↑/↓"),
        "screen = {screen:?}"
    );
}

#[test]
fn conjugation_screen_hides_the_column_for_a_single_candidate() {
    let model = conjugation_model(&["reclamo"]);
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");

    assert!(screen.contains("reclamo"), "screen = {screen:?}");
    assert!(!screen.contains("Sugestões"), "screen = {screen:?}");
    assert!(screen.contains("Campo: <Tab>"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_hint_fits_80_columns_when_there_are_candidates() {
    let model = conjugation_model(&["reclamando", "reclamendo", "reclamindo"]);
    let rows = conjugation_screen_rows(&model, 80, 24);

    assert_eq!(
        &rows[23],
        "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestões: Ctrl+↑/↓ Abortar: <Esc>",
        "hint must render intact at 80 columns, not truncated: rows = {rows:?}"
    );
}

fn conjugation_model_at(index: usize) -> Model {
    let mut model = conjugation_model(&["reclamo"]);
    if let AppFlow::ConjugatingVerb(state) = &mut model.flow {
        state.index = index;
    }
    model
}

#[test]
fn conjugation_screen_counts_the_two_substantivacao_steps() {
    let screen = conjugation_screen_rows(&conjugation_model_at(0), 80, 24).join("\n");
    assert!(
        screen.contains("Flexão 1/3: gerundio"),
        "screen = {screen:?}"
    );
}

#[test]
fn conjugation_screen_labels_the_substantivacao_step() {
    let screen = conjugation_screen_rows(&conjugation_model_at(1), 80, 24).join("\n");
    assert!(screen.contains("Substantivação 2/3"), "screen = {screen:?}");
    assert!(!screen.contains("Flexão"), "screen = {screen:?}");
}

#[test]
fn conjugation_screen_labels_the_plural_of_the_substantivacao() {
    let screen = conjugation_screen_rows(&conjugation_model_at(2), 80, 24).join("\n");
    assert!(
        screen.contains("Plural da substantivação 3/3"),
        "screen = {screen:?}"
    );
}

#[test]
fn enter_through_the_default_flexoes_lands_on_the_substantivacao_screen() {
    let mut model = Model {
        flow: AppFlow::AddingEntry(AddEntryState {
            steno: AppTextInput::new("-R"),
            translation: AppTextInput::new("reclamo"),
            category: Some(WordCategory::Verb),
            focused: AddField::Steno,
        }),
        ..Model::default()
    };
    for _ in 0..14 {
        let message = map_key(&model, KeyEvent::from(KeyCode::Enter)).unwrap();
        model = update(model, message).0;
    }
    let screen = conjugation_screen_rows(&model, 80, 24).join("\n");
    assert!(
        screen.contains("Substantivação 14/15"),
        "screen = {screen:?}"
    );
    assert!(screen.contains("-RS"), "screen = {screen:?}");
}

#[test]
fn result_list_shows_the_stored_steno_in_the_canonical_form() {
    let dictionary = Dictionary::from_pairs([("PRABGS", "paramos")]);
    let rows = render_result_list(&dictionary, &[0], 0, StenoForm::Canonical, 40, 1);
    assert!(
        rows[0].contains(r#""PRABGS": "paramos""#),
        "rows = {rows:?}"
    );
}

#[test]
fn result_list_shows_the_reduced_steno_in_the_reduced_form() {
    let dictionary = Dictionary::from_pairs([("PRABGS", "paramos")]);
    let rows = render_result_list(&dictionary, &[0], 0, StenoForm::Reduced, 40, 1);
    assert!(rows[0].contains(r#""PRAMS": "paramos""#), "rows = {rows:?}");
}

fn searching_paramos(form: StenoForm) -> Model {
    Model {
        dictionary: Dictionary::from_pairs([("PRABGS", "paramos")]),
        flow: AppFlow::Searching(SearchState {
            results: vec![0],
            ..Default::default()
        }),
        steno_form: form,
        ..Model::default()
    }
}

#[test]
fn search_hint_says_the_reduced_form_is_off() {
    let dump = dump_screen(&searching_paramos(StenoForm::Canonical), &Theme::default());
    assert!(
        dump.contains("Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (desligada)"),
        "{dump}"
    );
    assert!(dump.contains(r#""PRABGS": "paramos""#), "{dump}");
}

#[test]
fn search_hint_says_the_reduced_form_is_on() {
    let dump = dump_screen(&searching_paramos(StenoForm::Reduced), &Theme::default());
    assert!(
        dump.contains("Voltar: <Esc>   Rolar: <setas>   Forma reduzida: <Tab> (ligada)"),
        "{dump}"
    );
    assert!(dump.contains(r#""PRAMS": "paramos""#), "{dump}");
}

#[test]
fn search_screen_renders_in_a_narrow_terminal() {
    let model = searching_paramos(StenoForm::Reduced);
    let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
    terminal
        .draw(|f| stenust::ui::screens::search::render(&model, &Theme::default(), f))
        .unwrap();
}
