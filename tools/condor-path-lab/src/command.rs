//! Colon-command parsing for Path Lab (`:w`, `:reroll-goals`, …).
//!
//! Turns a raw command-line buffer into a typed `Command` for the app mode
//! machine. Commands mutate the session or document only through the app layer;
//! this module stays pure parse → enum with no filesystem side effects.

/// Parsed colon-command after optional leading `:` is stripped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Persist dirty document buffers (`:w` / `:write` / `:save`).
    Write,
    /// Request TUI exit without an implied save (`:q` / `:quit`).
    Quit,
    /// Save then quit (`:wq` / `:x`).
    WriteQuit,
    /// Discard dirty buffers and reload (`:e!` / `:discard`).
    Discard,
    /// Reroll Agent→Goal assignment seed for the active level.
    RerollGoals,
    /// Suspend the TUI and open the active LDtk project in the configured editor.
    ExternalEdit,
    /// Session-only identifier or solver-setting update: `:set <name> <value>`.
    Set { name: String, value: String },
    /// Single-trip grid proposal or saved pin operation.
    Preview(String),
    /// Show the in-TUI help overlay.
    Help,
    /// Unrecognized command text (surfaced in the status line).
    Unknown(String),
}

/// Parses a colon-command line into a [`Command`].
///
/// Leading `:` is optional. Unrecognized input becomes [`Command::Unknown`].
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
