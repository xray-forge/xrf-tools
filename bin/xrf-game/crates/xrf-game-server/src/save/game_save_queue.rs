use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

/// Work of the queue, which answers whoever asked for it.
type GameSaveWork = Box<dyn FnOnce() + Send>;

/// Thread that does the run's work on save files one at a time, in the order asked, so a load reads what the save asked
/// before it wrote.
///
/// Dropping it waits for the work already asked.
#[derive(Debug)]
pub(crate) struct GameSaveQueue {
  /// `None` only as the queue drops, which ends the thread.
  work: Option<Sender<GameSaveWork>>,
  worker: Option<JoinHandle<()>>,
}

impl GameSaveQueue {
  /// Starts the thread. When it does not start, the error is logged and all work is dropped unanswered.
  pub(crate) fn new() -> Self {
    let (sender, queued): (Sender<GameSaveWork>, Receiver<GameSaveWork>) = mpsc::channel();
    let worker: Option<JoinHandle<()>> = thread::Builder::new()
      .name(String::from("game saves"))
      .spawn(move || {
        for work in queued {
          work();
        }
      })
      .inspect_err(|error| log::error!("The thread of the saves did not start: {error}"))
      .ok();

    Self {
      work: Some(sender),
      worker,
    }
  }

  /// Adds `work` last. Work that the thread no longer takes is dropped with its reply channel, so its asker learns that
  /// no answer comes.
  pub(crate) fn push(&self, work: impl FnOnce() + Send + 'static) {
    if let Some(sender) = &self.work
      && sender.send(Box::new(work)).is_err()
    {
      log::error!("The thread of the saves has ended, so no save is written or read");
    }
  }

  /// Waits until all work asked before this call is done.
  pub(crate) fn finish(&self) {
    let (done, is_done): (Sender<()>, Receiver<()>) = mpsc::channel();

    self.push(move || {
      let _ = done.send(());
    });

    // Fails only when the thread has ended, which `push` logged.
    let _ = is_done.recv();
  }
}

impl Drop for GameSaveQueue {
  fn drop(&mut self) {
    drop(self.work.take());

    if let Some(worker) = self.worker.take()
      && worker.join().is_err()
    {
      log::error!("The thread of the saves panicked");
    }
  }
}
