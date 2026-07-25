//! Colon-command parsing for Path Lab (`:w`, `:reroll-goals`, …).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Write,
    Quit,
    WriteQuit,
    Discard,
    RerollGoals,
    Help,
    Unknown(String),
}

pub fn parse_command(input: &str) -> Command {
    let trimmed = input.trim().trim_start_matches(':').trim();
    match trimmed {
        "w" | "write" | "save" => Command::Write,
        "q" | "quit" => Command::Quit,
        "wq" | "x" => Command::WriteQuit,
        "e!" | "discard" => Command::Discard,
        "reroll-goals" => Command::RerollGoals,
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
    }
}
