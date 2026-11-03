use stenust::domain::steno::{add_asterisk, add_final_s, canonicalize_stroke};

#[test]
fn canonical_keeps_a_right_only_stroke() {
    assert_eq!(canonicalize_stroke("-R"), "-R");
}

#[test]
fn canonical_keeps_a_stroke_with_a_vowel() {
    assert_eq!(canonicalize_stroke("SABG"), "SABG");
}

#[test]
fn canonical_keeps_the_hyphen_when_no_vowel_or_asterisk() {
    assert_eq!(canonicalize_stroke("ST-S"), "ST-S");
}

#[test]
fn canonical_keeps_all_left_bank_before_the_vowel() {
    assert_eq!(canonicalize_stroke("SFRU"), "SFRU");
}

#[test]
fn canonical_keeps_an_asterisk_already_in_the_middle() {
    assert_eq!(canonicalize_stroke("R*R"), "R*R");
}

#[test]
fn canonicalization_is_idempotent() {
    for s in ["-R", "SABG", "ST-S", "SFRU", "R*R"] {
        assert_eq!(
            canonicalize_stroke(s),
            canonicalize_stroke(&canonicalize_stroke(s))
        );
    }
}

#[test]
fn asterisk_on_a_right_only_stroke_drops_the_hyphen() {
    assert_eq!(add_asterisk("-R"), "*R");
}

#[test]
fn asterisk_on_a_stroke_with_a_vowel_sits_in_the_middle() {
    assert_eq!(add_asterisk("SABG"), "SA*BG");
}

#[test]
fn asterisk_replaces_the_hyphen_boundary() {
    assert_eq!(add_asterisk("ST-S"), "ST*S");
}

#[test]
fn asterisk_is_idempotent() {
    assert_eq!(add_asterisk("*R"), "*R");
    assert_eq!(add_asterisk(&add_asterisk("SABG")), "SA*BG");
}

#[test]
fn canonical_drops_a_leading_space() {
    assert_eq!(canonicalize_stroke(" ABPD"), "ABPD");
}

#[test]
fn canonical_drops_an_internal_space() {
    assert_eq!(canonicalize_stroke("K ORD"), "KORD");
}

#[test]
fn asterisk_drops_whitespace() {
    assert_eq!(add_asterisk(" ABPD"), "A*BPD");
}

#[test]
fn final_s_joins_the_right_bank_of_the_root() {
    assert_eq!(add_final_s("TERBG"), "TERBGS");
    assert_eq!(add_final_s("RERW"), "RERWS");
    assert_eq!(add_final_s("-R"), "-RS");
}

#[test]
fn final_s_on_a_stroke_without_a_vowel_keeps_the_hyphen() {
    assert_eq!(add_final_s("SP"), "SP-S");
}

#[test]
fn final_s_sits_before_d_and_z_in_canonical_order() {
    assert_eq!(add_final_s("ABPD"), "ABPSD");
    assert_eq!(add_final_s("KTEUZ"), "KTEUSZ");
}

#[test]
fn final_s_is_idempotent() {
    assert_eq!(add_final_s("ST-S"), "ST-S");
    assert_eq!(add_final_s(&add_final_s("TERBG")), "TERBGS");
}

#[test]
fn final_s_drops_whitespace() {
    assert_eq!(add_final_s(" TERBG"), "TERBGS");
}
