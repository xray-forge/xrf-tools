use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use log::{Level, Record};

use crate::tail::log_entry::LogEntry;
use crate::tail::log_taken::LogTaken;

/// The last records logged at or above a level, kept as entries (level, target, message) for a viewer inside the
/// application, such as the game's console, which takes them as they come. It holds at most its capacity between two
/// takes, letting the oldest go and counting them; the log file keeps them all. Its level may be lowered and raised
/// while the application runs, as its viewer asks for more or less, so a record below it costs one atomic read.
#[derive(Debug)]
pub struct LogTail {
  /// The lowest level kept, as `Level as usize`: 1 for errors to 5 for traces.
  level: AtomicUsize,
  capacity: usize,
  queue: Mutex<LogTailQueue>,
}

/// What the tail holds between two takes.
#[derive(Debug, Default)]
struct LogTailQueue {
  entries: VecDeque<LogEntry>,
  dropped: usize,
}

impl LogTail {
  /// A tail of the records at `level` or above, holding at most `capacity` entries not yet taken.
  pub fn new(level: Level, capacity: usize) -> Self {
    Self {
      level: AtomicUsize::new(level as usize),
      capacity,
      queue: Mutex::new(LogTailQueue {
        entries: VecDeque::with_capacity(capacity),
        dropped: 0,
      }),
    }
  }

  /// The lowest level it keeps.
  pub fn get_level(&self) -> Level {
    Level::iter()
      .find(|level| *level as usize == self.level.load(Ordering::Relaxed))
      .unwrap_or(Level::Trace)
  }

  /// Keeps records at `level` or above from now; a record the logger itself filters out never reaches it.
  pub fn set_level(&self, level: Level) {
    self.level.store(level as usize, Ordering::Relaxed);
  }

  /// The entries kept since the last take, oldest first, and how many were let go meanwhile.
  pub fn take(&self) -> LogTaken {
    let mut queue = self.queue.lock().unwrap_or_else(PoisonError::into_inner);

    LogTaken {
      entries: queue.entries.drain(..).collect(),
      dropped: std::mem::take(&mut queue.dropped),
    }
  }

  /// Keeps `record` where it is at the tail's level or above, its message written once; the oldest entry is let go
  /// and counted where it is full.
  pub(crate) fn keep(&self, record: &Record<'_>) {
    if record.level() as usize > self.level.load(Ordering::Relaxed) || self.capacity == 0 {
      return;
    }

    // Written before the lock, so the logging thread holds it only to queue the entry.
    let entry: LogEntry = LogEntry {
      level: record.level(),
      target: record.target().to_owned(),
      message: record.args().to_string(),
    };
    let mut queue = self.queue.lock().unwrap_or_else(PoisonError::into_inner);

    if queue.entries.len() == self.capacity {
      queue.entries.pop_front();
      queue.dropped += 1;
    }

    queue.entries.push_back(entry);
  }
}
