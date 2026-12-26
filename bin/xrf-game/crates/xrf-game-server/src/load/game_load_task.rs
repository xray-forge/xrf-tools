use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;

use xrf_streaming::{LoadPriority, LoadWorkers};

/// Load on the shared workers, with the messages `M` it sends its runner in order. It queues with the view's loads, so
/// both share one bound on the pool.
///
/// Dropped early, the load finishes and its messages are discarded. A load whose worker handle is released before it
/// starts never runs.
pub(crate) struct GameLoadTask<M> {
  messages: Receiver<M>,
}

impl<M: Send + 'static> GameLoadTask<M> {
  /// Submits `load` to `workers` at `priority`. The load sends each message through the function it receives, which
  /// also wakes the runner through `waker`. It runs on a thread of the workers' pool, as does its parallel work.
  pub(crate) fn submit(
    workers: &LoadWorkers,
    priority: LoadPriority,
    waker: Waker,
    load: impl FnOnce(&dyn Fn(M)) + Send + 'static,
  ) -> Self {
    let (sender, messages) = mpsc::channel::<M>();

    workers.submit(priority, move || {
      let tell = |message: M| {
        // A closed channel means the runner dropped the load.
        if sender.send(message).is_ok() {
          waker.wake_by_ref();
        }
      };

      load(&tell);
    });

    Self { messages }
  }

  /// Takes the messages since the last take, in order. When the load ended with no message `is_answer` among them, adds
  /// `failed` last.
  pub(crate) fn take(&self, is_answer: impl Fn(&M) -> bool, failed: impl FnOnce() -> M) -> Vec<M> {
    let mut messages: Vec<M> = Vec::new();

    loop {
      match self.messages.try_recv() {
        Ok(message) => messages.push(message),
        Err(TryRecvError::Empty) => return messages,
        Err(TryRecvError::Disconnected) => {
          if !messages.iter().any(&is_answer) {
            messages.push(failed());
          }

          return messages;
        }
      }
    }
  }
}
