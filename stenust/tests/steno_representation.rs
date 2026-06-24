use stenust::domain::steno::Steno;

#[test]
fn presents_canonical_and_reduced_forms_together() {
    let steno = Steno::new("KEU");
    assert_eq!(steno.canonical(), "KEU");
    assert_eq!(steno.reduced(), "KI");
}

#[test]
fn reduced_form_collapses_the_i_vowel_marker() {
    assert_eq!(Steno::new("*EU").reduced(), "I");
}

#[test]
fn reduced_form_replaces_every_eu_occurrence() {
    assert_eq!(Steno::new("KEU/REU").reduced(), "KI/RI");
}
