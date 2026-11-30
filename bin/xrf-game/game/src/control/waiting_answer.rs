use std::time::Instant;

/// A request answered once every input it played has run out: its last step, a wait included, ends at `due`.
#[derive(Clone, Debug)]
pub(crate) struct WaitingAnswer {
  /// The request's id.
  pub id: String,
  /// When its last step ends.
  pub due: Instant,
  /// How many events it played.
  pub events: usize,
}
