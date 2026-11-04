use stenust::domain::dictionary::Dictionary;
use stenust::domain::search::{matches, search, search_by_steno, search_by_translation};
use stenust::domain::steno::StenoForm;

fn sample_dictionary() -> Dictionary {
    Dictionary::from_pairs([
        ("KAT", "gato"),
        ("KATS", "gatos"),
        ("KAU", "cao"),
        ("KOR", "correr"),
    ])
}

#[test]
fn finds_entries_whose_steno_contains_the_query() {
    let dictionary = sample_dictionary();

    let results = search_by_steno(&dictionary, "KAT");

    let stenos: Vec<&str> = results.iter().map(|entry| entry.steno.as_str()).collect();
    assert_eq!(stenos, vec!["KAT", "KATS"]);
}

#[test]
fn finds_entries_whose_translation_contains_the_query() {
    let dictionary = sample_dictionary();

    let results = search_by_translation(&dictionary, "gat");

    let translations: Vec<&str> = results
        .iter()
        .map(|entry| entry.translation.as_str())
        .collect();
    assert_eq!(translations, vec!["gato", "gatos"]);
}

#[test]
fn translation_search_is_case_insensitive() {
    let dictionary = sample_dictionary();

    let results = search_by_translation(&dictionary, "CORRER");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].translation, "correr");
}

#[test]
fn steno_search_is_case_insensitive() {
    let dictionary = sample_dictionary();

    let results = search_by_steno(&dictionary, "kor");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].steno, "KOR");
}

#[test]
fn returns_no_results_when_nothing_matches() {
    let dictionary = sample_dictionary();

    assert!(search_by_steno(&dictionary, "ZZZ").is_empty());
    assert!(search_by_translation(&dictionary, "xyz").is_empty());
}

#[test]
fn unified_search_matches_either_field() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("SKWR", "kata"), ("PWEU", "bebo")]);

    assert_eq!(search(&dictionary, "kat", StenoForm::Canonical), vec![0, 1]);
}

#[test]
fn empty_query_returns_every_entry() {
    let dictionary = sample_dictionary();

    assert_eq!(
        search(&dictionary, "", StenoForm::Canonical),
        vec![0, 1, 2, 3]
    );
}

#[test]
fn plain_query_matches_accented_and_unaccented_forms() {
    let dictionary = Dictionary::from_pairs([
        ("SKTA*EUBP", "distancia"),
        ("SKTAEUBPS", "distância"),
        ("KAT", "gato"),
    ]);

    assert_eq!(
        search(&dictionary, "distancia", StenoForm::Canonical),
        vec![0, 1]
    );
}

#[test]
fn accented_query_matches_only_the_accented_form() {
    let dictionary =
        Dictionary::from_pairs([("SKTA*EUBP", "distancia"), ("SKTAEUBPS", "distância")]);

    assert_eq!(
        search(&dictionary, "distância", StenoForm::Canonical),
        vec![1]
    );
}

#[test]
fn cedilla_folds_to_c_for_a_plain_query() {
    let dictionary = Dictionary::from_pairs([("SKAUS", "execução"), ("KAT", "gato")]);

    assert_eq!(
        search(&dictionary, "execucao", StenoForm::Canonical),
        vec![0]
    );
}

#[test]
fn plover_operators_are_searchable_content() {
    let dictionary = Dictionary::from_pairs([("EUWPHS", "{^i^}"), ("KAT", "gato")]);

    assert_eq!(search(&dictionary, "{^", StenoForm::Canonical), vec![0]);
}

#[test]
fn json_separators_do_not_match_every_entry() {
    let dictionary = Dictionary::from_pairs([
        ("KAT", "gato"),
        ("PHRO*R", "{PLOVER:TOGGLE}"),
        ("KAU", "cao"),
    ]);

    assert_eq!(search(&dictionary, ":", StenoForm::Canonical), vec![1]);
}

#[test]
fn quotes_only_match_when_they_are_part_of_the_value() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato"), ("KWOT", "\"citacao\"")]);

    assert_eq!(search(&dictionary, "\"", StenoForm::Canonical), vec![1]);
}

#[test]
fn matches_is_case_and_accent_aware() {
    assert!(matches("distância", "DISTANCIA"));
    assert!(!matches("distancia", "distância"));
    assert!(matches("{PLOVER:TOGGLE}", ":"));
}

#[test]
fn trailing_space_from_a_steno_stroke_does_not_break_the_query() {
    let dictionary = sample_dictionary();

    assert_eq!(
        search(&dictionary, "gato ", StenoForm::Canonical),
        vec![0, 1]
    );
}

#[test]
fn a_query_of_only_spaces_returns_every_entry() {
    let dictionary = sample_dictionary();

    assert_eq!(
        search(&dictionary, "  ", StenoForm::Canonical),
        vec![0, 1, 2, 3]
    );
}

fn reduced_dictionary() -> Dictionary {
    Dictionary::from_pairs([("KEU", "que"), ("KEU/REU", "quiri"), ("PRABGS", "paramos")])
}

#[test]
fn reduced_search_matches_the_reduced_steno() {
    assert_eq!(
        search(&reduced_dictionary(), "KI", StenoForm::Reduced),
        vec![0, 1]
    );
}

#[test]
fn reduced_search_no_longer_matches_the_canonical_keys() {
    assert_eq!(
        search(&reduced_dictionary(), "KEU", StenoForm::Reduced),
        Vec::<usize>::new()
    );
}

#[test]
fn canonical_search_still_matches_the_keys() {
    assert_eq!(
        search(&reduced_dictionary(), "KEU", StenoForm::Canonical),
        vec![0, 1]
    );
}

#[test]
fn reduced_search_ignores_case() {
    assert_eq!(
        search(&reduced_dictionary(), "prams", StenoForm::Reduced),
        vec![2]
    );
}

#[test]
fn reduced_search_matches_across_strokes() {
    assert_eq!(
        search(&reduced_dictionary(), "KI/RI", StenoForm::Reduced),
        vec![1]
    );
}

#[test]
fn reduced_search_still_matches_the_translation() {
    assert_eq!(
        search(&reduced_dictionary(), "paramos", StenoForm::Reduced),
        vec![2]
    );
}
