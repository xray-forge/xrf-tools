use log::LevelFilter;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Level `log level` sets, named as the console writes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum GameLogLevel {
  /// Errors alone.
  Error,
  /// Warnings and above.
  Warn,
  /// Information and above.
  Info,
  /// Debugging records and above.
  Debug,
  /// Every record.
  Trace,
  /// Nothing.
  Off,
  /// Startup rule from `RUST_LOG`, restored.
  Default,
}

impl GameLogLevel {
  /// Returns the level named `name`, if any.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    serde_json::from_value(Value::from(name)).ok()
  }

  /// Returns the logger's level, or `None` for the startup rule.
  pub(crate) fn get_filter(self) -> Option<LevelFilter> {
    match self {
      Self::Error => Some(LevelFilter::Error),
      Self::Warn => Some(LevelFilter::Warn),
      Self::Info => Some(LevelFilter::Info),
      Self::Debug => Some(LevelFilter::Debug),
      Self::Trace => Some(LevelFilter::Trace),
      Self::Off => Some(LevelFilter::Off),
      Self::Default => None,
    }
  }
}
