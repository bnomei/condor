//! Bounded text materialization for terminal cells.
//!
//! Truncates with a single ellipsis so inspector rows stay within column budgets.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Truncates `text` to `max_width` display columns, appending `…` when needed.
pub fn fit_width(text: &str, max_width: usize) -> String {
    if UnicodeWidthStr::width(text) <= max_width {
        return text.to_owned();
    }
    if max_width == 0 {
        return String::new();
    }

    let content_width = max_width.saturating_sub(1);
    let mut width = 0;
    let mut output = String::new();
    for character in text.chars() {
        let character_width = character.width().unwrap_or(0);
        if width + character_width > content_width {
            break;
        }
        output.push(character);
        width += character_width;
    }
    output.push('…');
    output
}

#[cfg(test)]
mod tests {
    use super::fit_width;

    #[test]
    fn short_text_is_unchanged() {
        assert_eq!(fit_width("BFS", 10), "BFS");
    }

    #[test]
    fn long_text_gets_ellipsis() {
        let out = fit_width("Visibility Graph", 8);
        assert!(out.ends_with('…'));
        assert!(out.chars().count() <= 8);
    }
}
