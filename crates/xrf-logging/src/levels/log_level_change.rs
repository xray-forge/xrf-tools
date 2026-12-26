use log::LevelFilter;

/// Level set at runtime for targets starting with `target`, or for all targets when `None`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogLevelChange {
  pub target: Option<String>,
  pub level: LevelFilter,
}
