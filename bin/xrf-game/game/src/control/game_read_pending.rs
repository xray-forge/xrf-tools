use std::fmt;
use std::sync::mpsc::{Receiver, TryRecvError};

use serde_json::Value;

/// A read's answer that comes later than its request: the loop replies on a channel at its next tick, and the reply is
/// made the agent's JSON where it is taken, on the main thread. Polled, never waited on; once the loop can no longer
/// reply it answers that the loop did not answer.
pub(crate) struct GameReadPending {
  /// Polls the reply once, describing it as it comes.
  take: Box<dyn FnMut() -> Option<Result<Value, String>>>,
}

impl GameReadPending {
  /// What a read answers once its loop stopped before replying.
  pub(crate) const LOST: &'static str = "the game loop did not answer: it stopped before it read";

  /// Awaits `reply`, made the agent's JSON by `describe` once it comes, or why it cannot be.
  pub(crate) fn new<R: 'static>(
    reply: Receiver<R>,
    describe: impl FnOnce(R) -> Result<Value, String> + 'static,
  ) -> Self {
    let mut describe: Option<_> = Some(describe);

    Self {
      take: Box::new(move || match reply.try_recv() {
        Ok(report) => describe.take().map(|describe| describe(report)),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(Err(String::from(Self::LOST))),
      }),
    }
  }

  /// The answer, once it came or can no longer come; none while it is still awaited. It answers once: poll it no more
  /// after that.
  pub(crate) fn try_take(&mut self) -> Option<Result<Value, String>> {
    (self.take)()
  }
}

impl fmt::Debug for GameReadPending {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.debug_struct("GameReadPending").finish_non_exhaustive()
  }
}
