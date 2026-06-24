use stenust::ui::theme::Theme;

#[test]
fn default_theme_uses_distinct_styles_per_state() {
    let theme = Theme::default();
    assert_ne!(theme.selected, theme.normal);
    assert_ne!(theme.title, theme.normal);
    assert_ne!(theme.description, theme.selected);
}
