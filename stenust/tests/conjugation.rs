use stenust::domain::conjugation::{
    ConjugationError, ConjugationTable, Flexao, FlexaoSlot, conjugate,
};

fn slot<'a>(flexoes: &'a [Flexao], name: &str) -> &'a Flexao {
    flexoes
        .iter()
        .find(|flexao| flexao.slot == name)
        .unwrap_or_else(|| panic!("missing flexão slot {name}"))
}

#[test]
#[ignore = "RED: RF-06/RNF-04 conjugation engine not implemented"]
fn default_table_generates_documented_word_and_steno_pairs() {
    let table = ConjugationTable::default();

    let flexoes = conjugate(&table, "reclamar", "-R");

    let pairs: Vec<(&str, &str)> = flexoes
        .iter()
        .map(|flexao| (flexao.word.as_str(), flexao.steno.as_str()))
        .collect();
    assert!(pairs.contains(&("reclamo", "-R")));
    assert!(pairs.contains(&("reclamei", "-R/*EU")));
    assert!(pairs.contains(&("reclamou", "-R/O*U")));
    assert!(pairs.contains(&("reclamará", "-R/RA*")));
    assert!(pairs.contains(&("reclamem", "-R/*EM")));
}

#[test]
#[ignore = "RED: RF-01.3/.5 conjugation engine not implemented"]
fn applies_word_ending_and_steno_template_to_each_slot() {
    let table = ConjugationTable {
        infinitive_ending: "ar".to_string(),
        slots: vec![
            FlexaoSlot::new("presente_eu", "o", "{root}"),
            FlexaoSlot::new("preterito_eu", "ei", "{root}/*EU"),
        ],
    };

    let flexoes = conjugate(&table, "reclamar", "-R");

    assert_eq!(slot(&flexoes, "presente_eu").word, "reclamo");
    assert_eq!(slot(&flexoes, "presente_eu").steno, "-R");
    assert_eq!(slot(&flexoes, "preterito_eu").word, "reclamei");
    assert_eq!(slot(&flexoes, "preterito_eu").steno, "-R/*EU");
}

#[test]
#[ignore = "RED: RF-06.1/.2 conjugation engine not implemented"]
fn editing_one_pattern_propagates_to_a_different_verb() {
    let table = ConjugationTable {
        infinitive_ending: "ar".to_string(),
        slots: vec![FlexaoSlot::new("preterito_eles", "aram", "{root}/RAO")],
    };

    let flexoes = conjugate(&table, "examinar", "SAM");

    assert_eq!(slot(&flexoes, "preterito_eles").word, "examinaram");
    assert_eq!(slot(&flexoes, "preterito_eles").steno, "SAM/RAO");
}

#[test]
#[ignore = "RED: RF-06.3 pattern validation not implemented"]
fn validate_rejects_a_table_with_duplicate_slot_names() {
    let table = ConjugationTable {
        infinitive_ending: "ar".to_string(),
        slots: vec![
            FlexaoSlot::new("presente_eu", "o", "{root}"),
            FlexaoSlot::new("presente_eu", "as", "*{root}"),
        ],
    };

    assert_eq!(
        table.validate(),
        Err(ConjugationError::DuplicateSlot("presente_eu".to_string()))
    );
}

#[test]
#[ignore = "RED: RF-06.3 pattern validation not implemented"]
fn validate_accepts_the_default_table() {
    assert!(ConjugationTable::default().validate().is_ok());
}
