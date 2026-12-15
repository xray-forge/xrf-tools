use std::time::Instant;

/// Request answered once its last step, trailing wait included, ends at `due`.
#[derive(Clone, Debug)]
pub(crate) struct WaitingAnswer {
  /// Request id.
  pub(crate) id: String,
  /// End of the last step.
  pub(crate) due: Instant,
  /// Events played.
  pub(crate) events: usize,
}
