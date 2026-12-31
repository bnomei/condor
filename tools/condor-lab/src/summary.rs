//! Plain-text catalog output for `condor-lab --summary`.

use super::CondorLabModel;

/// Formats row titles, summaries, and all metadata in catalog order.
///
/// Omits the TUI's detail text and styling. The caller writes the result.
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
