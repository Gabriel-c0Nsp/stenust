use ratatui::Terminal;
use ratatui::backend::TestBackend;
use stenust::ui::theme::Theme;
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
