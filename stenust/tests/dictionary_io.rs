use stenust::domain::dictionary::Dictionary;

#[test]
fn parses_plover_json_preserving_entry_order() {
    let json = "{\n\"S\": \"sim\",\n\"KAT\": \"gato\",\n\"KAU\": \"cao\"\n}";

    let dictionary = Dictionary::from_json(json).expect("valid Plover JSON should parse");

    let stenos: Vec<&str> = dictionary
        .entries()
        .iter()
        .map(|entry| entry.steno.as_str())
        .collect();
    assert_eq!(stenos, vec!["S", "KAT", "KAU"]);
    assert_eq!(dictionary.get("KAT"), Some("gato"));
}

#[test]
fn serializes_to_plover_format_one_entry_per_line() {
    let dictionary = Dictionary::from_pairs([("S", "sim"), ("KAT", "gato")]);

    let json = dictionary.to_json();

    let lines: Vec<&str> = json.lines().collect();
    assert_eq!(lines.first(), Some(&"{"));
    assert_eq!(lines.last(), Some(&"}"));
    assert!(json.contains("\"S\": \"sim\","));
    assert!(json.contains("\"KAT\": \"gato\""));
    assert!(
        !json.contains("  \""),
        "Plover keys must not be indented: {json}"
    );
}

#[test]
fn round_trips_a_dictionary_through_json() {
    let dictionary = Dictionary::from_pairs([("S", "sim"), ("KAT", "gato"), ("KAU", "cao")]);

    let reparsed =
        Dictionary::from_json(&dictionary.to_json()).expect("its own output should reparse");

    assert_eq!(reparsed.entries(), dictionary.entries());
}

#[test]
fn atomic_save_persists_and_reloads_from_disk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    let dictionary = Dictionary::from_pairs([("S", "sim"), ("KAT", "gato")]);

    dictionary
        .save_to(&path)
        .expect("atomic save should succeed");

    let loaded = Dictionary::load(&path).expect("saved file should load");
    assert_eq!(loaded.entries(), dictionary.entries());
}

#[test]
fn atomic_save_leaves_no_temporary_files_behind() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");

    Dictionary::from_pairs([("S", "sim")])
        .save_to(&path)
        .expect("atomic save should succeed");

    let leftovers: Vec<String> = std::fs::read_dir(dir.path())
        .expect("read temp dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "dict.json")
        .collect();
    assert!(
        leftovers.is_empty(),
        "unexpected temp artifacts: {leftovers:?}"
    );
}

#[test]
fn rejects_entries_whose_value_is_not_a_string() {
    let json = "{\n\"S\": 42\n}";

    let result = Dictionary::from_json(json);

    assert!(
        result.is_err(),
        "non-string value should become Err, not a silent entry"
    );
}

#[test]
fn rejects_malformed_json() {
    let json = "{\n\"S\": \"sim\"";

    let result = Dictionary::from_json(json);

    assert!(result.is_err(), "truncated JSON should become Err");
}
