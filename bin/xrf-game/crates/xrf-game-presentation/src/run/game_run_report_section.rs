use std::fmt;

use crate::run::game_run_report_row::GameRunReportRow;

/// Titled rows of a run's report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRunReportSection {
  pub title: &'static str,
  pub rows: Vec<GameRunReportRow>,
}

impl GameRunReportSection {
  /// Creates a section with no rows.
  pub(crate) fn new(title: &'static str) -> Self {
    Self {
      title,
      rows: Vec::new(),
    }
  }

  /// Adds the row `label`, or none when `value` is `None`.
  #[must_use]
  pub(crate) fn with(mut self, label: impl Into<String>, value: impl Into<Option<String>>) -> Self {
    if let Some(value) = value.into() {
      self.rows.push(GameRunReportRow {
        label: label.into(),
        value,
      });
    }

    self
  }
}

/// Formats the title, then each row on an indented line of its own.
impl fmt::Display for GameRunReportSection {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    writeln!(formatter, "{}", self.title)?;

    for GameRunReportRow { label, value } in &self.rows {
      writeln!(formatter, "  {label}: {value}")?;
    }

    Ok(())
  }
}
