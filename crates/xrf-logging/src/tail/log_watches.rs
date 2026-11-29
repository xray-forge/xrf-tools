use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Waker;

use log::Record;

use crate::tail::log_entry::LogEntry;
use crate::tail::log_watch::LogWatch;
use crate::tail::log_watch_slot::LogWatchSlot;

/// The watches armed on the process's logger, each waiting for the first record whose message or target holds its
/// text, logged after it was armed. The logger shows them every record it takes, the ones its levels let pass, so a
/// watch sees what the log file gets and no more; while none is armed a record costs one atomic read.
#[derive(Debug, Default)]
pub struct LogWatches {
  /// How many watches are armed and not yet met, read before anything else for every record.
  armed: AtomicUsize,
  next: AtomicU64,
  slots: Mutex<Vec<LogWatchSlot>>,
}

impl LogWatches {
  /// Arms a watch for the first record from now whose message or target holds `text`, as written, case and all,
  /// leaving out every record of the target `left_out` names exactly, where it names one (as the echo of a line the
  /// waiter itself runs would otherwise meet its own text); `waker` is woken once one does. Dropping the watch disarms
  /// it.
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
    // Counted under the lock its record is met under, so the count never falls below the slots waiting.
    self.armed.fetch_add(1, Ordering::AcqRel);
    drop(slots);

    LogWatch::new(Arc::clone(self), id)
  }

  /// How many watches wait for a record.
  pub fn count_armed(&self) -> usize {
    self.armed.load(Ordering::Acquire)
  }

  /// Shows the watches a record the logger took: each armed one whose text the record's message or target holds, and
  /// that does not leave the record's target out, keeps it and its waker is woken, outside the lock, as waking may log.
  /// Nothing is read or written while none is armed.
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

  /// The record the watch `id` met, once; none before.
  pub(crate) fn take_met(&self, id: u64) -> Option<LogEntry> {
    self.lock().iter_mut().find(|slot| slot.id == id)?.met.take()
  }

  /// Disarms the watch `id`, met or not.
  pub(crate) fn disarm(&self, id: u64) {
    let mut slots: MutexGuard<'_, Vec<LogWatchSlot>> = self.lock();

    if let Some(index) = slots.iter().position(|slot| slot.id == id) {
      let slot: LogWatchSlot = slots.swap_remove(index);

      // A met watch was counted out as it met.
      if !slot.is_met {
        self.armed.fetch_sub(1, Ordering::AcqRel);
      }
    }
  }

  fn lock(&self) -> MutexGuard<'_, Vec<LogWatchSlot>> {
    self.slots.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
