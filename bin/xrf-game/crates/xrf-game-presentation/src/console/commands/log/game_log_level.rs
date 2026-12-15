use log::LevelFilter;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A level `log level` sets, by the name its line writes: one of the logger's, or the startup rule taken back.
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
  /// The startup rule, from `RUST_LOG`, taken back.
  Default,
}

impl GameLogLevel {
  /// The level named `name` as a line writes it; none for a word that names none.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    serde_json::from_value(Value::from(name)).ok()
  }

  /// The logger's level it sets; none for the startup rule taken back.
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
