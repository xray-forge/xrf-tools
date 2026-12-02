use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::task::{Wake, Waker};

use sdl3::EventSubsystem;
use sdl3::event::{Event, EventSender, EventType};

/// Wakes the main thread from `Platform::wait`, so it sleeps until input, its own next work, or another thread's
/// request. It can be created before the platform starts; until attached (`Platform::attach`) wakes are only noted, and
/// the first wait after attaching returns at once. Wakes while a wake event is queued count as that one.
#[derive(Clone, Default)]
pub struct PlatformWaker {
  state: Arc<PlatformWakerState>,
}

/// Pushes the wake event, returning why it failed.
type PlatformWakePush = Box<dyn Fn() -> Result<(), String> + Send + Sync>;

/// Shared waker state. Waking threads and the main thread each write one flag and read the other, so every access is
/// `SeqCst`; weaker orders could lose a wake.
#[derive(Default)]
struct PlatformWakerState {
  /// Wake event push, set once the platform attaches.
  push: OnceLock<PlatformWakePush>,
  /// Whether the platform runs and accepts pushes.
  is_attached: AtomicBool,
  /// Whether a wake event is queued, or a wake awaits attachment. Set by the pushing wake and cleared only when the
  /// event is taken, so a skipped wake is always covered by a pending event.
  is_pending: AtomicBool,
}

impl PlatformWakerState {
  /// Pushes the wake event if the platform runs; a failed push leaves nothing pending, so the next wake retries.
  fn push(&self) {
    let Some(push) = self.push.get().filter(|_| self.is_attached.load(Ordering::SeqCst)) else {
      return;
    };

    if let Err(error) = push() {
      log::warn!("The main thread was not woken: {error}");
      self.is_pending.store(false, Ordering::SeqCst);
    }
  }
}

impl Wake for PlatformWakerState {
  fn wake(self: Arc<Self>) {
    self.wake_by_ref();
  }

  fn wake_by_ref(self: &Arc<Self>) {
    if !self.is_pending.swap(true, Ordering::SeqCst) {
      self.push();
    }
  }
}

impl PlatformWaker {
  /// Ends the main thread's current or next wait.
  pub fn wake(&self) {
    self.state.wake_by_ref();
  }

  /// Returns it as a standard `Waker`, for crates that know nothing of the platform.
  pub fn to_waker(&self) -> Waker {
    Waker::from(Arc::clone(&self.state))
  }

  /// Lets wakes reach `events` from now, pushing one for any earlier wake; SDL accepts pushes from any thread.
  pub(crate) fn attach(&self, events: &EventSubsystem) {
    let sender: EventSender = events.event_sender();

    self.attach_push(move || {
      // SDL's first user event number, which nothing else in the game pushes: the wait only has to return on it.
      sender
        .push_event(Event::User {
          timestamp: 0,
          window_id: 0,
          type_: EventType::User as u32,
          code: 0,
          data1: std::ptr::null_mut(),
          data2: std::ptr::null_mut(),
        })
        .map_err(|error| error.to_string())
    });
  }

  /// Lets wakes reach the platform through `push` from now, pushing one for any earlier wake.
  pub(crate) fn attach_push(&self, push: impl Fn() -> Result<(), String> + Send + Sync + 'static) {
    // A waker taken twice keeps its first way to push, which reaches the same queue.
    let _ = self.state.push.set(Box::new(push));

    self.state.is_attached.store(true, Ordering::SeqCst);

    if self.state.is_pending.load(Ordering::SeqCst) {
      self.state.push();
    }
  }

  /// Stops wakes reaching the closing event queue.
  pub(crate) fn detach(&self) {
    self.state.is_attached.store(false, Ordering::SeqCst);
  }

  /// Records that a wake event was taken, so the next wake pushes another. Called before the caller checks what threads
  /// delivered, so work behind a skipped wake is still seen.
  pub(crate) fn settle(&self) {
    self.state.is_pending.store(false, Ordering::SeqCst);
  }
}
