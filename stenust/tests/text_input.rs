use stenust::app::text_input::{EditOp, TextInput};

#[test]
fn insert_appends_and_advances_cursor() {
    let mut input = TextInput::default();
    for c in "gato".chars() {
        input.apply(EditOp::Insert(c));
    }
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 4);
}

#[test]
fn insert_at_cursor_in_the_middle() {
    let mut input = TextInput::new("gao");
    input.apply(EditOp::Home);
    input.apply(EditOp::Right);
    input.apply(EditOp::Right);
    input.apply(EditOp::Insert('t'));
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 3);
}

#[test]
fn backspace_removes_char_before_cursor() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Backspace);
    assert_eq!(input.value(), "gat");
    assert_eq!(input.cursor(), 3);
}

#[test]
fn backspace_at_start_is_a_noop() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Home);
    input.apply(EditOp::Backspace);
    assert_eq!(input.value(), "gato");
    assert_eq!(input.cursor(), 0);
}

#[test]
fn delete_removes_char_at_cursor() {
    let mut input = TextInput::new("gato");
    input.apply(EditOp::Home);
    input.apply(EditOp::Delete);
    assert_eq!(input.value(), "ato");
    assert_eq!(input.cursor(), 0);
}

#[test]
fn cursor_moves_respect_bounds() {
    let mut input = TextInput::new("oi");
    input.apply(EditOp::Right);
    assert_eq!(input.cursor(), 2);
    input.apply(EditOp::Home);
    input.apply(EditOp::Left);
    assert_eq!(input.cursor(), 0);
    input.apply(EditOp::End);
    assert_eq!(input.cursor(), 2);
}

#[test]
fn cursor_byte_handles_multibyte_chars() {
    let mut input = TextInput::new("ç");
    assert_eq!(input.char_count(), 1);
    assert_eq!(input.cursor(), 1);
    assert_eq!(input.cursor_byte(), 2);
    input.apply(EditOp::Insert('a'));
    assert_eq!(input.value(), "ça");
    assert_eq!(input.cursor(), 2);
}
