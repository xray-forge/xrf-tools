use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Waker;

use log::Record;

use crate::tail::log_entry::LogEntry;
use crate::tail::log_watch::LogWatch;
use crate::tail::log_watch_slot::LogWatchSlot;

/// Watches armed on the process logger, each waiting for the first later record whose message or target contains its
/// text. They see only records the levels pass; with none armed a record costs one atomic read.
#[derive(Debug, Default)]
pub struct LogWatches {
  /// Number of armed, unmatched watches.
  armed: AtomicUsize,
  next: AtomicU64,
  slots: Mutex<Vec<LogWatchSlot>>,
}

impl LogWatches {
  /// Arms a watch for the first later record whose message or target contains `text`, case-sensitive, skipping target
  /// `left_out` so a waiter's own echo does not match. `waker` is woken on a match; dropping the watch disarms it.
  pub fn arm(self: &Arc<Self>, text: &str, left_out: Option<&str>, waker: Waker) -> LogWatch {
    let id: u64 = self.next.fetch_add(1, Ordering::Relaxed);
    let mut slots: MutexGuard<'_, Vec<LogWatchSlot>> = self.lock();

    slots.push(LogWatchSlot {
      id,
      text: text.to_owned(),
      left_out: left_out.map(str::to_owned),
      waker,
      is_met: false,
      met: None,
    });
    // Counted under the lock that matching takes, so the count never falls below the waiting slots.
    self.armed.fetch_add(1, Ordering::AcqRel);
    drop(slots);

    LogWatch::new(Arc::clone(self), id)
  }

  /// Returns the number of waiting watches.
  pub fn count_armed(&self) -> usize {
    self.armed.load(Ordering::Acquire)
  }

  /// Matches `record` against armed watches, storing it and waking their wakers outside the lock, since waking may log.
  /// Does nothing while none is armed.
  pub fn see(&self, record: &Record<'_>) {
    if self.armed.load(Ordering::Acquire) == 0 {
      return;
    }

    let message: String = record.args().to_string();
    let target: &str = record.target();
    let mut woken: Vec<Waker> = Vec::new();

    for slot in self
      .lock()
      .iter_mut()
      .filter(|slot| !slot.is_met && slot.left_out.as_deref() != Some(target))
    {
      if message.contains(&slot.text) || target.contains(&slot.text) {
        slot.is_met = true;
        slot.met = Some(LogEntry {
          level: record.level(),
          target: target.to_owned(),
          message: message.clone(),
        });
        self.armed.fetch_sub(1, Ordering::AcqRel);
        woken.push(slot.waker.clone());
      }
    }

    for waker in woken {
      waker.wake();
    }
  }

  /// Takes the record watch `id` matched, once.
  pub(crate) fn take_met(&self, id: u64) -> Option<LogEntry> {
    self.lock().iter_mut().find(|slot| slot.id == id)?.met.take()
  }

  /// Disarms watch `id`.
  pub(crate) fn disarm(&self, id: u64) {
    let mut slots: MutexGuard<'_, Vec<LogWatchSlot>> = self.lock();

    if let Some(index) = slots.iter().position(|slot| slot.id == id) {
      let slot: LogWatchSlot = slots.swap_remove(index);

      // A matched watch is already out of the count.
      if !slot.is_met {
        self.armed.fetch_sub(1, Ordering::AcqRel);
      }
    }
  }

  fn lock(&self) -> MutexGuard<'_, Vec<LogWatchSlot>> {
    self.slots.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
