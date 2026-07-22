use stenust::domain::conflict::{detect_conflict, detect_conflict_in, detect_conflicts};
use stenust::domain::dictionary::Dictionary;
use stenust::domain::entry::Entry;

fn sample_dictionary() -> Dictionary {
    Dictionary::from_pairs([("S", "sim"), ("KAT", "gato"), ("KAU", "cao")])
}

#[test]
fn flags_a_steno_already_mapped_to_a_different_translation() {
    let dictionary = sample_dictionary();

    let conflict =
        detect_conflict(&dictionary, "KAT", "gata").expect("KAT already maps to a different word");

    assert_eq!(conflict.steno, "KAT");
    assert_eq!(conflict.existing_translation, "gato");
    assert_eq!(conflict.new_translation, "gata");
}

#[test]
fn reports_the_json_line_of_the_conflicting_entry() {
    let dictionary = sample_dictionary();

    let conflict = detect_conflict(&dictionary, "KAU", "cau").expect("conflict expected");

    assert_eq!(conflict.line, 4);
}

#[test]
fn does_not_flag_an_identical_translation_as_a_conflict() {
    let dictionary = sample_dictionary();

    assert!(detect_conflict(&dictionary, "KAT", "gato").is_none());
}

#[test]
fn does_not_flag_an_unseen_steno_as_a_conflict() {
    let dictionary = sample_dictionary();

    assert!(detect_conflict(&dictionary, "NEW", "novo").is_none());
}

#[test]
fn scans_a_batch_of_flexao_candidates_for_conflicts() {
    let dictionary = sample_dictionary();
    let candidates = [
        Entry::new("KAT", "gata"),
        Entry::new("NEW", "novo"),
        Entry::new("S", "sigma"),
    ];

    let conflicts = detect_conflicts(&dictionary, &candidates);

    let conflicting_stenos: Vec<&str> = conflicts.iter().map(|c| c.steno.as_str()).collect();
    assert_eq!(conflicting_stenos, vec!["KAT", "S"]);
}

#[test]
fn detect_conflict_in_finds_a_clash_with_the_dictionary() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");

    let conflict = stenust::domain::conflict::detect_conflict_in(&dictionary, &[], "KAT", "gata")
        .expect("expected a conflict against the dictionary");

    assert_eq!(conflict.existing_translation, "gato");
    assert_eq!(conflict.new_translation, "gata");
}

#[test]
fn detect_conflict_in_finds_a_clash_with_the_pending_batch() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    let conflict =
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAT", "gata")
            .expect("a staged entry the dictionary has not seen must still conflict");

    assert_eq!(conflict.existing_translation, "gato");
}

#[test]
fn a_conflict_inside_the_batch_has_no_file_line() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    let conflict =
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAT", "gata")
            .expect("expected a conflict");

    assert_eq!(
        conflict.line, 0,
        "a staged entry is not in the file yet, so it has no line"
    );
}

#[test]
fn detect_conflict_in_is_quiet_when_nothing_clashes() {
    let mut dictionary = Dictionary::default();
    dictionary.insert("KAT", "gato");
    let pending = vec![stenust::domain::entry::Entry::new("KATS", "gatos")];

    assert_eq!(
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAU", "cao"),
        None
    );
}

#[test]
fn an_identical_staged_entry_is_not_a_conflict() {
    let dictionary = Dictionary::default();
    let pending = vec![stenust::domain::entry::Entry::new("KAT", "gato")];

    assert_eq!(
        stenust::domain::conflict::detect_conflict_in(&dictionary, &pending, "KAT", "gato"),
        None
    );
}

#[test]
fn dictionary_conflict_takes_precedence_over_pending_batch() {
    let dictionary = Dictionary::from_pairs([("KAT", "gato")]);
    let dictionary_line = dictionary
        .line_of("KAT")
        .expect("KAT should be in dictionary");

    let pending = vec![Entry::new("KAT", "gata")];

    let conflict =
        detect_conflict_in(&dictionary, &pending, "KAT", "gatinha").expect("expected a conflict");

    assert_eq!(
        conflict.existing_translation, "gato",
        "dictionary translation should be reported, not the staged one"
    );
    assert_eq!(
        conflict.line, dictionary_line,
        "dictionary entry has a real file line, pending entries have line 0"
    );
}
