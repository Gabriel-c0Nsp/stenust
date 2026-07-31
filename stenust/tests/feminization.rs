use stenust::domain::feminize::{feminize_steno, feminize_word};

#[test]
fn consonant_ending_appends_a() {
    assert_eq!(feminize_word("Doutor").as_deref(), Some("Doutora"));
    assert_eq!(feminize_word("professor").as_deref(), Some("professora"));
}

#[test]
fn o_ending_becomes_a() {
    assert_eq!(feminize_word("gato").as_deref(), Some("gata"));
    assert_eq!(feminize_word("menino").as_deref(), Some("menina"));
}

#[test]
fn a_ending_has_no_feminine() {
    assert_eq!(feminize_word("menina"), None);
    assert_eq!(feminize_word("Maria"), None);
}

#[test]
fn empty_word_has_no_feminine() {
    assert_eq!(feminize_word(""), None);
}

#[test]
fn feminine_steno_adds_the_asterisk() {
    assert_eq!(feminize_steno("-R"), "*R");
    assert_eq!(feminize_steno("SABG"), "SA*BG");
}
