use std::fmt;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

/// Answer requested from another thread, delivered once on a channel and mapped on the asking thread. It is polled,
/// never waited on. When the replier is gone it answers its lost reason, and past an optional deadline its deadline
/// reason, so a hung thread blocks nobody. Used by console replies, bridge reads and captures, developer panel reads
/// and inspector picks.
pub struct Pending<T> {
  /// Polls the reply once, mapping it on arrival.
  receive: Box<dyn FnMut() -> Result<T, TryRecvError>>,
  /// Answer once nothing can reply.
  lost: String,
  /// Deadline and its reason; `None` waits while anything can reply.
  deadline: Option<PendingDeadline>,
}

/// Pending answer deadline and its reason.
struct PendingDeadline {
  at: Instant,
  reason: String,
}

impl<T: 'static> Pending<T> {
  /// Awaits `reply`, mapped by `map`, answering `lost` when nothing can reply.
  pub fn new<R: 'static>(reply: Receiver<R>, map: impl FnOnce(R) -> T + 'static, lost: impl Into<String>) -> Self {
    let mut map: Option<_> = Some(map);

    Self {
      // A reply comes once; a second, which nothing sends, is taken as nothing more to come.
      receive: Box::new(move || {
        let value: R = reply.try_recv()?;

        map.take().map(|map| map(value)).ok_or(TryRecvError::Disconnected)
      }),
      lost: lost.into(),
      deadline: None,
    }
  }

  /// Adds a deadline at `at` with `reason`, keeping an earlier existing one.
  #[must_use]
  pub fn until(mut self, at: Instant, reason: impl Into<String>) -> Self {
    if self.deadline.as_ref().is_none_or(|deadline| at < deadline.at) {
      self.deadline = Some(PendingDeadline {
        at,
        reason: reason.into(),
      });
    }

    self
  }

  /// Returns the deadline, if any.
  pub fn get_deadline(&self) -> Option<Instant> {
    self.deadline.as_ref().map(|deadline| deadline.at)
  }

  /// Takes the answer at `now`: the reply once arrived, the lost reason when nothing can reply, or the deadline reason
  /// when late; `None` while waiting. A reply that arrived wins over a passed deadline. Answers once; do not poll
  /// after.
  pub fn try_take(&mut self, now: Instant) -> Option<Result<T, String>> {
    match (self.receive)() {
      Ok(answer) => Some(Ok(answer)),
      Err(TryRecvError::Disconnected) => Some(Err(self.lost.clone())),
      Err(TryRecvError::Empty) => self
        .deadline
        .as_ref()
        .filter(|deadline| now >= deadline.at)
        .map(|deadline| Err(deadline.reason.clone())),
    }
  }
}

impl<T> fmt::Debug for Pending<T> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("Pending")
      .field("lost", &self.lost)
      .field("deadline", &self.deadline.as_ref().map(|deadline| deadline.at))
      .finish_non_exhaustive()
  }
}
