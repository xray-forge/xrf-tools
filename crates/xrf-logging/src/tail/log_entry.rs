use log::Level;

/// Record kept by a tail: level, target module and message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogEntry {
  pub level: Level,
  pub target: String,
  pub message: String,
}
