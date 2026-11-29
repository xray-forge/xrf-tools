use log::LevelFilter;

/// A level set while the application runs, laid over the rules it started with: every target whose name starts with
/// `target` logs at `level` or above, or every target where it names none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogLevelChange {
  pub target: Option<String>,
  pub level: LevelFilter,
}
