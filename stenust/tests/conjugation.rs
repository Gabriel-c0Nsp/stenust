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
fn default_table_generates_documented_word_and_steno_pairs() {
    let table = ConjugationTable::default();
    let flexoes = conjugate(&table, "reclamo", "-R");
    let pairs: Vec<(&str, &str)> = flexoes
        .iter()
        .map(|flexao| (flexao.words[0].as_str(), flexao.steno.as_str()))
        .collect();
    assert!(pairs.contains(&("reclamo", "-R")));
    assert!(pairs.contains(&("reclama", "*R")));
    assert!(pairs.contains(&("reclamei", "-R/*EU")));
    assert!(pairs.contains(&("reclamou", "-R/O*U")));
    assert!(pairs.contains(&("reclamará", "-R/RA*")));
    assert!(pairs.contains(&("reclamem", "-R/*EBG")));
}

#[test]
fn applies_word_and_steno_templates_to_each_slot() {
    let table = ConjugationTable {
        slots: vec![
            FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
            FlexaoSlot::new("preterito_eu", "{^raiz}ei", "{raiz}/*EU"),
        ],
    };
    let flexoes = conjugate(&table, "reclamo", "-R");
    assert_eq!(slot(&flexoes, "presente_eu").words, vec!["reclamo"]);
    assert_eq!(slot(&flexoes, "presente_eu").steno, "-R");
    assert_eq!(slot(&flexoes, "preterito_eu").words, vec!["reclamei"]);
    assert_eq!(slot(&flexoes, "preterito_eu").steno, "-R/*EU");
}

#[test]
fn editing_one_pattern_propagates_to_a_different_verb() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::new(
            "preterito_eles",
            "{^raiz}aram",
            "{raiz}/RAO",
        )],
    };
    let flexoes = conjugate(&table, "examino", "SAM");
    assert_eq!(slot(&flexoes, "preterito_eles").words, vec!["examinaram"]);
    assert_eq!(slot(&flexoes, "preterito_eles").steno, "SAM/RAO");
}

#[test]
fn validate_rejects_a_table_with_duplicate_slot_names() {
    let table = ConjugationTable {
        slots: vec![
            FlexaoSlot::new("presente_eu", "{raiz}", "{raiz}"),
            FlexaoSlot::new("presente_eu", "{^raiz}a", "*{raiz}"),
        ],
    };
    assert_eq!(
        table.validate(),
        Err(ConjugationError::DuplicateSlot("presente_eu".to_string()))
    );
}

#[test]
fn validate_rejects_a_template_without_the_root() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::new("quebrado", "ei", "{raiz}/*EU")],
    };
    assert_eq!(
        table.validate(),
        Err(ConjugationError::MissingRoot("quebrado".to_string()))
    );
}

#[test]
fn validate_accepts_the_default_table() {
    assert!(ConjugationTable::default().validate().is_ok());
}

#[test]
fn a_slot_with_alternatives_expands_every_word_template() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives(
            "gerundio",
            &["{^raiz}ando", "{^raiz}endo", "{^raiz}indo"],
            "{raiz}/*D",
        )],
    };

    let flexoes = conjugate(&table, "examino", "SABG");

    assert_eq!(
        slot(&flexoes, "gerundio").words,
        vec!["examinando", "examinendo", "examinindo"]
    );
    assert_eq!(slot(&flexoes, "gerundio").steno, "SABG/*D");
}

#[test]
fn validate_rejects_a_slot_without_any_word_template() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives("vazio", &[], "{raiz}/*D")],
    };

    assert_eq!(
        table.validate(),
        Err(ConjugationError::MissingRoot("vazio".to_string()))
    );
}

#[test]
fn validate_rejects_alternatives_when_one_of_them_lacks_the_root() {
    let table = ConjugationTable {
        slots: vec![FlexaoSlot::with_alternatives(
            "gerundio",
            &["{^raiz}ando", "endo"],
            "{raiz}/*D",
        )],
    };

    assert_eq!(
        table.validate(),
        Err(ConjugationError::MissingRoot("gerundio".to_string()))
    );
}

#[test]
fn the_default_table_covers_gerundio_and_presente_eles() {
    let table = ConjugationTable::default();
    let names: Vec<&str> = table.slots.iter().map(|slot| slot.name.as_str()).collect();

    assert_eq!(
        names,
        vec![
            "presente_eu",
            "presente_ele",
            "infinitivo",
            "gerundio",
            "preterito_eu",
            "preterito_ele",
            "futuro_ele",
            "futuro_eles",
            "futuro_preterito",
            "mais_que_perfeito",
            "imperfeito_subjuntivo",
            "presente_eles",
            "subjuntivo_eles",
        ]
    );

    let flexoes = conjugate(&table, "examino", "SABG");
    assert_eq!(slot(&flexoes, "gerundio").steno, "SABG/*D");
    assert_eq!(
        slot(&flexoes, "gerundio").words,
        vec!["examinando", "examinendo", "examinindo"]
    );
    assert_eq!(slot(&flexoes, "presente_eles").steno, "SABG/A*BG");
    assert_eq!(slot(&flexoes, "presente_eles").words, vec!["examinam"]);
}
