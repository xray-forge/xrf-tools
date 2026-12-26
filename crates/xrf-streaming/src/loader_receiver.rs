use std::sync::mpsc::{Receiver, Sender, TryIter, TryRecvError, channel};
use std::sync::{Mutex, PoisonError};

/// Receiving end of a loader's channel that is `Sync`, which a bare `Receiver` is not.
///
/// It is read through `&mut self` only, so its lock is never contended.
pub struct LoaderReceiver<T> {
  receiver: Mutex<Receiver<T>>,
}

impl<T> LoaderReceiver<T> {
  /// Creates a channel with this receiving end.
  pub fn channel() -> (Sender<T>, Self) {
    let (sender, receiver) = channel();

    (
      sender,
      Self {
        receiver: Mutex::new(receiver),
      },
    )
  }

  /// Returns the next message already sent, without waiting.
  pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
    self
      .receiver
      .get_mut()
      .unwrap_or_else(PoisonError::into_inner)
      .try_recv()
  }

  /// Takes the loader's single answer once it is sent, and leaves `pending` empty.
  ///
  /// A loader gone without answering, such as one that panicked, also empties it, logged with `what` it loads.
  pub fn take_answer(pending: &mut Option<Self>, what: &str) -> Option<T> {
    let answer: Result<T, TryRecvError> = pending.as_mut()?.try_recv();

    match answer {
      Ok(value) => {
        *pending = None;

        Some(value)
      }
      Err(TryRecvError::Empty) => None,
      Err(TryRecvError::Disconnected) => {
        *pending = None;
        log::error!("The {what} loader stopped without answering");

        None
      }
    }
  }

  /// Returns every message already sent, without waiting.
  pub fn try_iter(&mut self) -> TryIter<'_, T> {
    self
      .receiver
      .get_mut()
      .unwrap_or_else(PoisonError::into_inner)
      .try_iter()
  }
}
