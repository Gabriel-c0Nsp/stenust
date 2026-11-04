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
        ("FPLRA", "JA"),
        ("KTFPA", "GA"),
        ("SLRA", "XA"),
        ("KTA", "DA"),
        ("TPA", "BA"),
        ("FPA", "MA"),
        ("LRA", "NA"),
        ("TFA", "VA"),
        ("SKA", "CA"),
    ]);
}

#[test]
fn applies_left_chords_by_priority_and_keeps_leftover_keys_in_place() {
    assert_reduces(&[
        ("SKTA", "SDA"),
        ("KTFPLRA", "DJA"),
        ("KTRA", "DRA"),
        ("TPLA", "BLA"),
    ]);
}

#[test]
fn reduces_each_right_bank_chord() {
    assert_reduces(&[
        ("ARWBP", "AX"),
        ("ABPGH", "AJ"),
        ("ABP", "AN"),
        ("ABG", "AM"),
        ("AGH", "AL"),
        ("APH", "AK"),
        ("AW", "AF"),
    ]);
}

#[test]
fn applies_right_chords_by_priority() {
    assert_reduces(&[
        ("ARWBPGH", "AXL"),
        ("AWBP", "AFN"),
        ("ABPG", "ANG"),
        ("AWP", "AFP"),
        ("APHT", "AKT"),
    ]);
}

#[test]
fn reduces_vowel_groups_without_asterisk() {
    assert_reduces(&[
        ("KAOEU", "KUI"),
        ("KAOE", "KEI"),
        ("KAEU", "KAI"),
        ("KOEU", "KOI"),
        ("KEU", "KI"),
        ("KAO", "KAO"),
        ("KOU", "KOU"),
        ("KAE", "KAE"),
    ]);
}

#[test]
fn keeps_the_asterisk_and_only_turns_eu_into_i() {
    assert_reduces(&[
        ("*EU", "*I"),
        ("KA*EU", "KA*I"),
        ("KO*EU", "KO*I"),
        ("KAO*EU", "KAO*I"),
        ("KAO*E", "KAO*E"),
        ("KO*U", "KO*U"),
    ]);
}

#[test]
fn keeps_the_hyphen_rule_of_the_layout() {
    assert_reduces(&[("-BG", "-M"), ("TP-BG", "B-M"), ("ST-S", "ST-S")]);
}

#[test]
fn reduces_the_apostila_examples() {
    assert_reduces(&[
        ("PRABGS", "PRAMS"),
        ("KTLRAOEPH", "DNEIK"),
        ("KFPUBP", "KMUN"),
        ("AWBP", "AFN"),
        ("KAOBPT", "KAONT"),
        ("LRAEUGHS", "NAILS"),
        ("TAEUPHS", "TAIKS"),
        ("RAOEUP", "RUIP"),
        ("FRA*BPG", "FRA*NG"),
        ("SKTUW", "SDUF"),
    ]);
}

#[test]
fn reduces_each_stroke_separately() {
    assert_reduces(&[
        ("KEU/REU", "KI/RI"),
        ("-R/*EU", "-R/*I"),
        ("-R/O*U", "-R/O*U"),
        ("KEU/#S", "KI/#S"),
    ]);
}

#[test]
fn leaves_strokes_outside_the_layout_untouched() {
    assert_reduces(&[
        ("#KEU", "#KEU"),
        ("12", "12"),
        ("keu", "keu"),
        ("TPBG", "TPBG"),
        ("KXEU", "KXEU"),
        ("KKEU", "KKEU"),
    ]);
}

#[test]
fn leaves_strokes_out_of_canonical_order_untouched() {
    assert_reduces(&[
        ("TPS", "TPS"),
        ("KTS", "KTS"),
        ("TKA", "TKA"),
        ("KUE", "KUE"),
        ("KEEU", "KEEU"),
        ("K**EU", "K**EU"),
        ("KA-A", "KA-A"),
        ("-", "-"),
    ]);
}
