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
fn atomic_save_leaves_destination_and_temp_dir_untouched_on_failure() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    std::fs::create_dir(&path).expect("create destination directory");
    let marker = path.join("existing-marker.txt");
    std::fs::write(&marker, "pre-existing content").expect("write marker file");

    let result = Dictionary::from_pairs([("S", "sim")]).save_to(&path);

    assert!(
        result.is_err(),
        "saving to a path occupied by a directory should fail"
    );
    assert!(
        path.is_dir(),
        "the destination directory must survive a failed save"
    );
    assert_eq!(
        std::fs::read_to_string(&marker).expect("read marker file"),
        "pre-existing content",
        "pre-existing content at the destination must be untouched"
    );

    let entries: Vec<String> = std::fs::read_dir(dir.path())
        .expect("read temp dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        entries,
        vec!["dict.json".to_string()],
        "no temp artifact should remain alongside the destination: {entries:?}"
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

#[test]
fn open_creates_an_empty_dictionary_when_the_file_is_missing() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("ainda-nao-existe.json");

    let dictionary = Dictionary::open(&path).expect("a missing path should open empty");

    assert!(dictionary.is_empty());
    assert_eq!(dictionary.path(), Some(path.as_path()));
    assert!(!path.exists(), "open must not create the file");
}

#[test]
fn open_loads_an_existing_dictionary() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    Dictionary::from_pairs([("S", "sim")])
        .save_to(&path)
        .expect("save");

    let dictionary = Dictionary::open(&path).expect("an existing file should load");

    assert_eq!(dictionary.get("S"), Some("sim"));
    assert_eq!(dictionary.path(), Some(path.as_path()));
}

#[test]
fn save_reuses_the_path_captured_on_open() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("dict.json");
    let mut dictionary = Dictionary::open(&path).expect("open");
    dictionary.insert("KAT", "gato");

    dictionary
        .save()
        .expect("save should reuse the path from open");

    let reloaded = Dictionary::load(&path).expect("load");
    assert_eq!(reloaded.get("KAT"), Some("gato"));
}

#[test]
fn save_without_a_path_is_an_error() {
    let dictionary = Dictionary::from_pairs([("S", "sim")]);

    let result = dictionary.save();

    assert!(
        result.is_err(),
        "a dictionary without a path has nowhere to write"
    );
}
