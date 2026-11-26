mod ui;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

fn should_quit(code: KeyCode, modifiers: KeyModifiers) -> bool {
    matches!(code, KeyCode::Char('q') | KeyCode::Esc)
        || (code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ratatui::run(|terminal| {
        loop {
            terminal.draw(ui::draw)?;
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && should_quit(key.code, key.modifiers) {
                    break;
                }
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn render_to_string(width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(ui::draw).unwrap();
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..height {
            for x in 0..width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn renders_full_layout_with_now_playing_panel() {
        let screen = render_to_string(120, 35);
        assert!(screen.contains("Spotuify"));
        assert!(screen.contains("Tu biblioteca"));
        assert!(screen.contains("Daily Mix 1"));
        assert!(screen.contains("Blinding Lights"));
        assert!(screen.contains("A continuación"));
        assert!(screen.contains("01:24 / 03:20"));
    }

    #[test]
    fn renders_compact_and_tiny_layouts_without_panicking() {
        let compact = render_to_string(80, 24);
        assert!(compact.contains("Spotuify"));
        assert!(compact.contains("Daily Mix 1"));
        assert!(!compact.contains("A continuación"));

        let _tiny = render_to_string(40, 15);
    }

    #[test]
    fn quits_on_expected_keys() {
        assert!(should_quit(KeyCode::Char('q'), KeyModifiers::NONE));
        assert!(should_quit(KeyCode::Esc, KeyModifiers::NONE));
        assert!(should_quit(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(!should_quit(KeyCode::Char(' '), KeyModifiers::NONE));
    }
}
