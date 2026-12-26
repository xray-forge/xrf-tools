use std::fmt;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

/// Answer requested from another thread, received once on a channel, mapped on the polling thread and never waited on.
///
/// It fails with the lost reason when the replying side is gone, and with the deadline's reason past an optional
/// deadline.
pub struct Pending<T> {
  /// Polls the reply once, mapping it on arrival.
  receive: Box<dyn FnMut() -> Result<T, TryRecvError>>,
  /// Reason given when nothing can reply any more.
  lost: String,
  /// Deadline and its reason; `None` waits as long as a reply can arrive.
  deadline: Option<PendingDeadline>,
}

/// Deadline of a pending answer and its reason.
struct PendingDeadline {
  at: Instant,
  reason: String,
}

impl<T: 'static> Pending<T> {
  /// Awaits `reply`, mapped by `map`, and fails with `lost` when nothing can reply.
  pub fn new<R: 'static>(reply: Receiver<R>, map: impl FnOnce(R) -> T + 'static, lost: impl Into<String>) -> Self {
    let mut map: Option<_> = Some(map);

    Self {
      // The map runs once, so a second reply, which nothing sends, counts as a closed channel.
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

  /// Takes the answer at `now`, or returns `None` while waiting.
  ///
  /// Fails with the lost reason when nothing can reply, or with the deadline's reason when late. A reply that arrived
  /// wins over a passed deadline. Do not poll after an answer.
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
