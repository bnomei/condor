//! Single-line truncation by Unicode display width for terminal labels.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Returns fitting text unchanged, otherwise reserves one column for `…`.
///
/// If truncation is needed and no columns are available, returns an empty
/// string. The prefix is measured character by character and may split a
/// multi-character grapheme cluster.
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
