use super::CondorLabModel;

/// Renders deterministic grouped text over the same model the TUI will use.
#[must_use]
pub fn render_summary(model: &CondorLabModel) -> String {
    let mut output = String::from("Condor Lab Summary\n");

    for section in model.sections() {
        output.push('\n');
        output.push_str(section.title());
        output.push('\n');

        for row in section.rows() {
            output.push_str("- ");
            output.push_str(row.title());
            output.push_str(": ");
            output.push_str(row.summary());
            output.push('\n');

            for (label, value) in row.metadata() {
                output.push_str("  ");
                output.push_str(label);
                output.push_str(": ");
                output.push_str(value);
                output.push('\n');
            }
        }
    }

    output
}
