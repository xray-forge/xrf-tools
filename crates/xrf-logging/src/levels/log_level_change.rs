use log::LevelFilter;

/// Runtime level over the start rules: targets starting with `target`, or all targets when `None`, log at `level` or
/// above.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogLevelChange {
  pub target: Option<String>,
  pub level: LevelFilter,
}
