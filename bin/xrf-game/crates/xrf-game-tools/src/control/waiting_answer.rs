use std::time::Instant;

/// Input request, answered when its last step, trailing wait included, ends at `due`.
#[derive(Clone, Debug)]
pub(crate) struct WaitingAnswer {
  /// Request id.
  pub(crate) id: String,
  /// End of the last step.
  pub(crate) due: Instant,
  /// Number of events in the request.
  pub(crate) events: usize,
}
