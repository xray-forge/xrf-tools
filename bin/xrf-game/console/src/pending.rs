use std::fmt;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

/// An answer asked of another thread and answered later: what was asked replies once on a channel, and the reply is
/// made the asker's answer by a mapping where it is taken, on the asker's thread. It is polled, never waited on. Once
/// nothing can reply any more it answers its lost reason, and past its deadline, where it has one, its deadline's
/// reason, so a thread that hangs without stopping holds nobody for good.
///
/// The console's later lines, the bridge's reads and captures, the developer panels' reads and the inspector's pick are
/// all one of these.
pub struct Pending<T> {
  /// Polls the reply once, mapping it as it comes.
  receive: Box<dyn FnMut() -> Result<T, TryRecvError>>,
  /// What it answers once nothing can reply.
  lost: String,
  /// When it gives up, and why it says it did; none where it waits as long as something can reply.
  deadline: Option<PendingDeadline>,
}

/// When a pending answer gives up, and what it answers then.
struct PendingDeadline {
  at: Instant,
  reason: String,
}

impl<T: 'static> Pending<T> {
  /// Awaits `reply`, made the answer by `map` once it comes, answering `lost` once nothing can reply.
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

  /// The same, giving up at `at` with `reason` where no answer came by then; an earlier deadline it has stays.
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

  /// When it gives up, none where it waits as long as something can reply.
  pub fn get_deadline(&self) -> Option<Instant> {
    self.deadline.as_ref().map(|deadline| deadline.at)
  }

  /// The answer at `now` once it came; once nothing can reply, the lost reason as its error; past the deadline, the
  /// deadline's reason as its error; none while it is still awaited. It answers once: poll it no more after that. An
  /// answer that came is taken over a deadline passed since.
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
