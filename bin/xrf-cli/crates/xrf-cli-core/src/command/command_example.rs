use serde::Serialize;

/// Command line shown in a command's help and reference.
#[derive(Debug, Serialize)]
pub struct CommandExample {
  /// Purpose of the line, as an instruction without a final period.
  pub about: &'static str,
  /// Whole line, `xrf-cli` included, with no quoted arguments.
  pub line: &'static str,
}

impl CommandExample {
  /// Formats `examples` for the end of a command's help.
  pub(crate) fn format_help(examples: &[Self]) -> String {
    let lines: String = examples
      .iter()
      .map(|example| format!("\n  {}:\n    {}", example.about, example.line))
      .collect();

    format!("Examples:{lines}")
  }
}
