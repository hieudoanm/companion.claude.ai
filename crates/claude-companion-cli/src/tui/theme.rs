//! Colour palette approximating omni's ANSI-256 theme (itself matching the
//! old Go CLI's lipgloss colours).

use ratatui::style::{Color, Modifier, Style};

fn ansi(v: u8) -> Color {
    Color::Indexed(v)
}

/// Warning / thinking amber.
pub fn warning() -> Style {
    Style::default().fg(ansi(220))
}

/// Dim / muted text.
pub fn dim() -> Style {
    Style::default().fg(ansi(240))
}

/// Status line / footer text.
pub fn footer() -> Style {
    Style::default().fg(ansi(243))
}

/// Chat role labels.
pub fn label_user() -> Style {
    Style::default().fg(ansi(99)).add_modifier(Modifier::BOLD)
}

pub fn label_assistant() -> Style {
    Style::default().fg(ansi(42)).add_modifier(Modifier::BOLD)
}

pub fn label_error() -> Style {
    Style::default().fg(ansi(196)).add_modifier(Modifier::BOLD)
}

/// Chat message box background.
pub fn chat_bg() -> Style {
    Style::default().bg(ansi(233))
}

/// Chat input box border.
pub fn input_border() -> Style {
    Style::default().fg(ansi(39))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_have_expected_colors() {
        assert_eq!(warning().fg, Some(Color::Indexed(220)));
        assert_eq!(dim().fg, Some(Color::Indexed(240)));
        assert_eq!(footer().fg, Some(Color::Indexed(243)));
        assert_eq!(label_user().fg, Some(Color::Indexed(99)));
        assert_eq!(label_assistant().fg, Some(Color::Indexed(42)));
        assert_eq!(label_error().fg, Some(Color::Indexed(196)));
        assert_eq!(chat_bg().bg, Some(Color::Indexed(233)));
        assert_eq!(input_border().fg, Some(Color::Indexed(39)));
    }

    #[test]
    fn role_labels_are_bold() {
        assert!(label_user().add_modifier.contains(Modifier::BOLD));
        assert!(label_assistant().add_modifier.contains(Modifier::BOLD));
        assert!(label_error().add_modifier.contains(Modifier::BOLD));
    }
}
