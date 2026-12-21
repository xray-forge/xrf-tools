use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::task::Waker;

use xrf_streaming::{LoadPriority, LoadWorkers};

/// A load run on the shared workers and the messages `M` it sends its runner, in order, each waking the runner, which
/// goes on meanwhile. It queues with every other load, by its workers' handle and its class, so a level the game reads
/// shares the pool's one bound with the view's loads. Dropped early, its load finishes alone and its messages are
/// discarded; one whose handle is released before it starts never runs.
pub(crate) struct GameLoadTask<M> {
  messages: Receiver<M>,
}

impl<M: Send + 'static> GameLoadTask<M> {
  /// Submits `load` to `workers` at `priority`, which tells its runner each message through the function it is lent,
  /// waking the runner through `waker`. Its parallel work runs on the workers' pool, on whose thread it runs.
  pub(crate) fn submit(
    workers: &LoadWorkers,
    priority: LoadPriority,
    waker: Waker,
    load: impl FnOnce(&dyn Fn(M)) + Send + 'static,
  ) -> Self {
    let (sender, messages) = mpsc::channel::<M>();

    workers.submit(priority, move || {
      let tell = |message: M| {
        // A runner that stopped waiting has let the load go.
        if sender.send(message).is_ok() {
          waker.wake_by_ref();
        }
      };

      load(&tell);
    });

    Self { messages }
  }

  /// Takes the messages since the last take, in order. A load that ended, or was dropped unrun, with no message
  /// `is_answer` failed, its answer being `failed`, added last.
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
