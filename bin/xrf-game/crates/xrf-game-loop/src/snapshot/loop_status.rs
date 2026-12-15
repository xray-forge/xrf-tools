use xrf_error::{XrfError, XrfResult};

/// Whether the loop steps, so presentation can stop on a dead loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopStatus {
  Running,
  /// A step faulted or the thread panicked; the loop stopped at `tick`.
  Faulted {
    tick: u64,
    message: String,
  },
  /// The loop was stopped, as dropping it does.
  Stopped,
}

impl LoopStatus {
  /// Checks that the loop still steps.
  ///
  /// # Errors
  ///
  /// Returns the fault a step met, or the thread end.
  pub fn check(&self) -> XrfResult<()> {
    match self {
      Self::Running => Ok(()),
      Self::Faulted { tick, message } => Err(XrfError::internal(format!(
        "the game loop faulted at tick {tick}: {message}"
      ))),
      Self::Stopped => Err(XrfError::internal("the game loop stopped")),
    }
  }
}
