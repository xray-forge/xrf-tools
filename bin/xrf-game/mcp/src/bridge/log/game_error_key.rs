use log::Level;

/// What groups warnings and errors together: one level, target and message.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameErrorKey {
  /// The records' level.
  pub(crate) level: Level,
  /// What logged them.
  pub(crate) target: String,
  /// Their message, whole.
  pub(crate) text: String,
}
