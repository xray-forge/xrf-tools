use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::scheduling::system_thread_id::SystemThreadId;
use crate::scheduling::thread_pulse::ThreadPulse;

/// Heartbeats of the process's threads that have one.
static HEARTBEATS: Mutex<Vec<Arc<Shared>>> = Mutex::new(Vec::new());

/// Sign of life of a thread that works in turns, for a watch over threads that no longer answer.
///
/// The thread holds it while it runs: it calls [`beat`](Self::beat) at the start of each turn, and
/// [`rest`](Self::rest) before a wait that may take any time. A thread that stays in one turn is stuck. Dropping it
/// ends the watch.
#[derive(Debug)]
pub struct ThreadHeartbeat {
  shared: Arc<Shared>,
  /// Keeps it on its thread.
  _thread: PhantomData<*const ()>,
}

#[derive(Debug)]
struct Shared {
  name: &'static str,
  thread: SystemThreadId,
  /// Count of turns and rests, odd during a turn. The thread alone writes it.
  beats: AtomicU64,
}

impl ThreadHeartbeat {
  /// Starts the heartbeat of the calling thread at rest. `name` is the thread's own, by which a dump shows it too.
  pub fn start(name: &'static str) -> Self {
    let shared: Arc<Shared> = Arc::new(Shared {
      name,
      thread: SystemThreadId::of_current(),
      beats: AtomicU64::new(0),
    });

    Self::lock().push(Arc::clone(&shared));

    Self {
      shared,
      _thread: PhantomData,
    }
  }

  /// Starts a turn, which ends the last one.
  pub fn beat(&self) {
    let beats: u64 = self.shared.beats.load(Ordering::Relaxed);

    // The next odd count.
    self.shared.beats.store((beats + 1) | 1, Ordering::Relaxed);
  }

  /// Ends the turn before a wait, which may take any time.
  pub fn rest(&self) {
    let beats: u64 = self.shared.beats.load(Ordering::Relaxed);

    self.shared.beats.store(beats + (beats & 1), Ordering::Relaxed);
  }

  /// Reads every heartbeat of the process, in the order they started.
  pub fn read_all() -> Vec<ThreadPulse> {
    Self::lock()
      .iter()
      .map(|shared| ThreadPulse {
        name: shared.name,
        thread: shared.thread,
        beats: shared.beats.load(Ordering::Relaxed),
      })
      .collect()
  }

  fn lock() -> MutexGuard<'static, Vec<Arc<Shared>>> {
    HEARTBEATS.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Drop for ThreadHeartbeat {
  fn drop(&mut self) {
    Self::lock().retain(|shared| !Arc::ptr_eq(shared, &self.shared));
  }
}
