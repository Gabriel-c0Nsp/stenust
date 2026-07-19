use stenust::domain::dictionary::Dictionary;
use stenust::domain::search::{search_by_steno, search_by_translation};

fn sample_dictionary() -> Dictionary {
    Dictionary::from_pairs([
        ("KAT", "gato"),
        ("KATS", "gatos"),
        ("KAU", "cao"),
        ("KOR", "correr"),
    ])
}

#[test]
#[ignore = "RED: RF-03.1 steno search not implemented"]
fn finds_entries_whose_steno_contains_the_query() {
    let dictionary = sample_dictionary();

    let results = search_by_steno(&dictionary, "KAT");

    let stenos: Vec<&str> = results.iter().map(|entry| entry.steno.as_str()).collect();
    assert_eq!(stenos, vec!["KAT", "KATS"]);
}

#[test]
#[ignore = "RED: RF-03.2 translation search not implemented"]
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
#[ignore = "RED: RF-03.2 translation search not implemented"]
fn translation_search_is_case_insensitive() {
    let dictionary = sample_dictionary();

    let results = search_by_translation(&dictionary, "GATO");

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].translation, "gato");
}

#[test]
#[ignore = "RED: RF-03.1/.2 search not implemented"]
fn returns_no_results_when_nothing_matches() {
    let dictionary = sample_dictionary();

    assert!(search_by_steno(&dictionary, "ZZZ").is_empty());
    assert!(search_by_translation(&dictionary, "xyz").is_empty());
}
