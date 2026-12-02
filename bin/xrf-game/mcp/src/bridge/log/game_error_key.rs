use log::Level;

/// Grouping key of warnings and errors: level, target and message.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameErrorKey {
  /// Record level.
  pub(crate) level: Level,
  /// Logging target.
  pub(crate) target: String,
  /// Whole message.
  pub(crate) text: String,
}
