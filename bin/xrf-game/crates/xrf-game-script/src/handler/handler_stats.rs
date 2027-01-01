/// Counts of a handler's calls since the game's start or load.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HandlerStats {
  pub called: u64,
  /// Calls that refused the event.
  pub refused: u64,
  /// Calls that failed.
  pub failed: u64,
  /// Reason of the latest failed call.
  pub last_error: Option<String>,
}
