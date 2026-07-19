use stenust::domain::pluralize::{pluralize_steno, pluralize_word};

#[test]
#[ignore = "RED: RF-01.4 pluralization not implemented"]
fn pluralizes_words_ending_in_a_vowel_by_adding_s() {
    assert_eq!(pluralize_word("casa"), "casas");
    assert_eq!(pluralize_word("gato"), "gatos");
}

#[test]
#[ignore = "RED: RF-01.4 pluralization not implemented"]
fn pluralizes_words_ending_in_ao_to_oes() {
    assert_eq!(pluralize_word("visão"), "visões");
}

#[test]
#[ignore = "RED: RF-01.4 pluralization not implemented"]
fn pluralizes_a_plain_steno_by_appending_s() {
    assert_eq!(pluralize_steno("VIH"), "VIHS");
    assert_eq!(pluralize_steno("TERWP"), "TERWPS");
}

#[test]
#[ignore = "RED: RF-01.4 pluralization not implemented"]
fn pluralizes_a_steno_ending_in_d_or_s_with_z() {
    assert_eq!(pluralize_steno("TO*D"), "TO*DZ");
    assert_eq!(pluralize_steno("PO*D"), "PO*DZ");
}
