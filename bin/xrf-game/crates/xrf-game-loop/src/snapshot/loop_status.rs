use xrf_error::{XrfError, XrfResult};

/// Status of the loop, so presentation can stop on a dead one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopStatus {
  Running,
  /// Fault or panic that stopped the loop at `tick`.
  Faulted {
    tick: u64,
    message: String,
  },
  /// Loop stopped normally, as when dropped.
  Stopped,
}

impl LoopStatus {
  /// Checks that the loop still steps.
  ///
  /// # Errors
  ///
  /// Returns the fault that stopped the loop, or an error for a stopped loop.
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
