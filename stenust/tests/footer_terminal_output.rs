use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;
use stenust::ui::theme::Theme;
use stenust::ui::widgets::footer::Footer;

#[derive(Clone, Default)]
struct CapturedTerminal(Rc<RefCell<Vec<u8>>>);

impl Write for CapturedTerminal {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn render_footer_to_terminal(width: u16) -> String {
    let theme = Theme::default();
    let area = Rect::new(0, 0, width, 1);
    let mut buffer = Buffer::empty(area);
    Footer::new(&theme, None, 0).render(area, &mut buffer);

    let captured = CapturedTerminal::default();
    let mut backend = CrosstermBackend::new(captured.clone());
    backend
        .draw(Buffer::empty(area).diff(&buffer).into_iter())
        .expect("draw");
    Backend::flush(&mut backend).expect("flush");

    let bytes = captured.0.borrow().clone();
    String::from_utf8(bytes).expect("valid utf8")
}

fn strip_escapes(written: &str) -> String {
    let mut visible = String::new();
    let mut chars = written.chars().peekable();

    while let Some(current) = chars.next() {
        if current != '\u{1b}' {
            visible.push(current);
            continue;
        }
        match chars.next() {
            Some(']') => {
                while let Some(inner) = chars.next() {
                    if inner == '\u{7}' {
                        break;
                    }
                    if inner == '\u{1b}' && chars.peek() == Some(&'\\') {
                        chars.next();
                        break;
                    }
                }
            }
            Some('[') => {
                for inner in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&inner) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }

    visible
}

#[test]
fn the_hyperlink_does_not_eat_any_visible_character() {
    let written = render_footer_to_terminal(80);

    let expected = format!(
        "considere deixar uma estrela :)   Gabriel-c0Nsp   v{}",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(
        strip_escapes(&written),
        expected,
        "ratatui skips cells whose symbol carries an escape sequence, so the \
         patched cells must carry the characters they displace"
    );
}

#[test]
fn the_author_reaches_the_terminal_wrapped_in_osc_8() {
    let written = render_footer_to_terminal(80);

    assert!(
        written.contains("\x1b]8;;https://github.com/Gabriel-c0Nsp/stenust\x07"),
        "missing the OSC 8 opening sequence: {written:?}"
    );
    assert!(
        written.contains("\x1b]8;;\x07"),
        "missing the OSC 8 closing sequence: {written:?}"
    );
}

#[test]
fn the_link_text_is_written_as_one_unbroken_run() {
    let written = render_footer_to_terminal(80);

    let open = "\x1b]8;;https://github.com/Gabriel-c0Nsp/stenust\x07";
    let start = written.find(open).expect("opening sequence") + open.len();
    let end = written[start..]
        .find("\x1b]8;;\x07")
        .expect("closing sequence")
        + start;

    assert_eq!(
        &written[start..end],
        "Gabriel-c0Nsp",
        "a cursor jump between the sequences splits the link and the terminal \
         stops treating it as one clickable target"
    );
}

#[test]
fn a_narrow_footer_emits_no_hyperlink_at_all() {
    let written = render_footer_to_terminal(20);

    assert!(
        !written.contains("\x1b]8;;"),
        "a truncated credits line must not emit a half-written hyperlink: {written:?}"
    );
}
