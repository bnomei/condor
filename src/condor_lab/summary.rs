//! Plain-text summary renderer for Condor Lab catalog rows.
//!
//! Non-interactive stdout path for `condor-lab --summary`. Deterministic
//! section/row order matching [`CondorLabModel::sections`]; no ANSI codes.

use super::CondorLabModel;

/// Renders deterministic grouped plain text from `model` (stdout-safe, no ANSI).
///
/// Section order and row order match [`CondorLabModel::sections`].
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
