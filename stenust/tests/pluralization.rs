use stenust::domain::pluralize::{pluralize_steno, pluralize_word};

#[test]
fn pluralizes_words_ending_in_a_vowel_by_adding_s() {
    assert_eq!(pluralize_word("casa"), vec!["casas"]);
    assert_eq!(pluralize_word("gato"), vec!["gatos"]);
}

#[test]
fn pluralizes_words_ending_in_ao_to_oes() {
    assert_eq!(pluralize_word("visão"), vec!["visões"]);
}

#[test]
fn pluralizes_a_plain_steno_by_appending_s() {
    assert_eq!(pluralize_steno("VIH"), vec!["VIHS"]);
    assert_eq!(pluralize_steno("TERWP"), vec!["TERWPS"]);
}

#[test]
fn pluralizes_a_steno_ending_in_d_or_s_with_z() {
    assert_eq!(pluralize_steno("TO*D"), vec!["TO*DZ"]);
    assert_eq!(pluralize_steno("PO*D"), vec!["PO*DZ"]);
    assert_eq!(pluralize_steno("KREUS"), vec!["KREUSZ"]);
}

#[test]
fn pluralizes_a_steno_ending_in_z_by_inserting_s_before_it() {
    assert_eq!(pluralize_steno("AZ"), vec!["ASZ"]);
    assert_eq!(pluralize_steno("A*Z"), vec!["A*SZ"]);
    assert_eq!(pluralize_steno("KOEUZ"), vec!["KOEUSZ"]);
}

#[test]
fn cao_sao_and_zao_endings_are_unambiguous() {
    assert_eq!(pluralize_word("ação"), vec!["ações"]);
    assert_eq!(pluralize_word("profissão"), vec!["profissões"]);
    assert_eq!(pluralize_word("razão"), vec!["razões"]);
}

#[test]
fn other_ao_endings_offer_all_three_forms_most_common_first() {
    assert_eq!(
        pluralize_word("cidadão"),
        vec!["cidadões", "cidadãos", "cidadães"]
    );
}

#[test]
fn pluralizes_l_endings_with_their_own_vowel() {
    assert_eq!(pluralize_word("animal"), vec!["animais"]);
    assert_eq!(pluralize_word("papel"), vec!["papéis"]);
    assert_eq!(pluralize_word("lençol"), vec!["lençóis"]);
    assert_eq!(pluralize_word("paul"), vec!["pauis"]);
}

#[test]
fn pluralizes_m_endings_with_ns() {
    assert_eq!(pluralize_word("homem"), vec!["homens"]);
}

#[test]
fn pluralizes_r_and_z_endings_with_es() {
    assert_eq!(pluralize_word("mar"), vec!["mares"]);
    assert_eq!(pluralize_word("luz"), vec!["luzes"]);
}

#[test]
fn n_endings_fall_through_to_the_default_s_branch() {
    assert_eq!(
        pluralize_word("hifen"),
        vec!["hifens"],
        "-n deliberately has no dedicated rule and falls through to the default +s branch, not +es"
    );
    assert_eq!(
        pluralize_word("polen"),
        vec!["polens"],
        "-n deliberately has no dedicated rule and falls through to the default +s branch, not +es"
    );
}

#[test]
fn s_endings_offer_both_the_invariable_and_the_es_form() {
    assert_eq!(pluralize_word("lápis"), vec!["lápis", "lápises"]);
}

#[test]
fn x_endings_are_invariable() {
    assert_eq!(pluralize_word("tórax"), vec!["tórax"]);
}

#[test]
fn the_stem_keeps_its_original_case() {
    assert_eq!(pluralize_word("Visão"), vec!["Visões"]);
}

#[test]
fn the_plural_of_a_substantivated_steno_adds_z() {
    assert_eq!(pluralize_steno("TERBGS"), vec!["TERBGSZ"]);
    assert_eq!(pluralize_steno("SP-S"), vec!["SP-SZ"]);
}

#[test]
fn a_steno_already_ending_in_sz_has_no_distinct_plural() {
    assert_eq!(pluralize_steno("KTEUSZ"), vec!["KTEUSZ"]);
}
