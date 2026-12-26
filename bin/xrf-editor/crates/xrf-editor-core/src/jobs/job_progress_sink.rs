use std::sync::{PoisonError, RwLock, RwLockReadGuard};

use tauri::ipc::Channel;
use xrf_job::{JobProgress, ProgressSink};

/// Sends a job's progress to the webview currently watching it.
pub(super) struct JobProgressSink {
  channel: RwLock<Option<Channel<JobProgress>>>,
}

impl JobProgressSink {
  /// Creates a sink that reports to `channel`.
  pub(super) fn new(channel: Channel<JobProgress>) -> Self {
    Self {
      channel: RwLock::new(Some(channel)),
    }
  }

  /// Creates a sink without a watcher.
  pub(super) fn detached() -> Self {
    Self {
      channel: RwLock::new(None),
    }
  }

  /// Reports to `channel` from now on, replacing the previous one.
  pub(super) fn attach(&self, channel: Channel<JobProgress>) {
    *self.channel.write().unwrap_or_else(PoisonError::into_inner) = Some(channel);
  }

  /// Locks the channel, ignoring poison: it stays valid after a panic, and refusing to report would freeze the
  /// watcher's progress bar.
  fn read(&self) -> RwLockReadGuard<'_, Option<Channel<JobProgress>>> {
    self.channel.read().unwrap_or_else(PoisonError::into_inner)
  }
}

impl ProgressSink for JobProgressSink {
  fn report(&self, progress: &JobProgress) {
    if let Some(channel) = self.read().as_ref()
      && let Err(error) = channel.send(progress.clone())
    {
      log::debug!("Dropped a job progress update: {error}");
    }
  }
}
