//! Parses TUI colon commands. [`crate::App::execute_command_text`] applies them.

/// Parsed colon-command after optional leading `:` is stripped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Save the dirty project or external level (`:w` / `:write` / `:save`).
    Write,
    /// Request exit only if the document is clean (`:q` / `:quit`).
    Quit,
    /// Quit only after a successful save (`:wq` / `:x`).
    WriteQuit,
    /// Reload the dirty file and clear patch history (`:e!` / `:discard`).
    Discard,
    /// Advance the session seed and refresh the active level's assignments.
    RerollGoals,
    /// Request an external editor for the file that owns the active level.
    ExternalEdit,
    /// Session-only identifier or solver-setting update: `:set <name> <value>`.
    Set { name: String, value: String },
    /// Preview request or session pin operation, parsed by the preview handler.
    Preview(String),
    /// Show the in-TUI help overlay.
    Help,
    /// Unrecognized command text (surfaced in the status line).
    Unknown(String),
}

/// Parses a colon-command line into a [`Command`].
///
/// The leading `:` is optional. `:set` keeps the rest of the line after the
/// name as one value. Unrecognized input becomes [`Command::Unknown`].
pub fn parse_command(input: &str) -> Command {
    let trimmed = input.trim().trim_start_matches(':').trim();
    match trimmed {
        "w" | "write" | "save" => Command::Write,
        "q" | "quit" => Command::Quit,
        "wq" | "x" => Command::WriteQuit,
        "e!" | "discard" => Command::Discard,
        "reroll-goals" => Command::RerollGoals,
        "edit" | "external-edit" => Command::ExternalEdit,
        "preview" => Command::Preview(String::new()),
        command if command.starts_with("preview ") => Command::Preview(command[8..].trim().into()),
        command if command.starts_with("set ") => {
            let mut parts = command[4..].splitn(2, char::is_whitespace);
            let Some(name) = parts.next().filter(|part| !part.is_empty()) else {
                return Command::Unknown(command.into());
            };
            let Some(value) = parts.next().map(str::trim).filter(|part| !part.is_empty()) else {
                return Command::Unknown(command.into());
            };
            Command::Set {
                name: name.into(),
                value: value.into(),
            }
        }
        "h" | "help" | "?" => Command::Help,
        other => Command::Unknown(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_core_commands() {
        assert_eq!(parse_command(":w"), Command::Write);
        assert_eq!(parse_command("reroll-goals"), Command::RerollGoals);
        assert_eq!(parse_command(":wq"), Command::WriteQuit);
        assert_eq!(parse_command(":external-edit"), Command::ExternalEdit);
        assert_eq!(
            parse_command(":set budget 12"),
            Command::Set {
                name: "budget".into(),
                value: "12".into()
            }
        );
    }
}
