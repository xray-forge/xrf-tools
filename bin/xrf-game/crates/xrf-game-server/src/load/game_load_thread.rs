use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;
use std::thread;

use xrf_error::XrfResult;

/// A load's own thread and the messages `M` it sends its runner, in order, each waking the runner, which goes on
/// meanwhile. Dropped early, its thread finishes alone and its messages are discarded.
pub(crate) struct GameLoadThread<M> {
  messages: Receiver<M>,
}

impl<M: Send + 'static> GameLoadThread<M> {
  /// Starts `load` on a thread named `name`, which tells its runner each message through the function it is lent,
  /// waking the runner through `waker`.
  ///
  /// # Errors
  ///
  /// Returns an error when the thread cannot start.
  pub(crate) fn spawn(name: &str, waker: Waker, load: impl FnOnce(&dyn Fn(M)) + Send + 'static) -> XrfResult<Self> {
    let (sender, messages) = mpsc::channel::<M>();

    thread::Builder::new().name(name.to_owned()).spawn(move || {
      let tell = |message: M| {
        // A runner that stopped waiting has let the load go.
        if sender.send(message).is_ok() {
          waker.wake_by_ref();
        }
      };

      load(&tell);
    })?;

    Ok(Self { messages })
  }

  /// Takes the messages since the last take, in order. A thread that ended with no message `is_answer` panicked, its
  /// answer being `panicked`, added last.
  pub(crate) fn take(&self, is_answer: impl Fn(&M) -> bool, panicked: impl FnOnce() -> M) -> Vec<M> {
    let mut messages: Vec<M> = Vec::new();

    loop {
      match self.messages.try_recv() {
        Ok(message) => messages.push(message),
        Err(TryRecvError::Empty) => return messages,
        Err(TryRecvError::Disconnected) => {
          if !messages.iter().any(&is_answer) {
            messages.push(panicked());
          }

          return messages;
        }
      }
    }
  }
}
