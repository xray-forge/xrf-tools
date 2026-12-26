use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};

use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_render::WorldState;
use xrf_fs::format_path;
#[cfg(any(windows, test))]
use xrf_renderer_contract::RenderViewportId;

use crate::viewer::recording::{RecordingOutcome, SlotRecording};

/// Single recording slot of the level viewer, whose viewport the world hears while the slot is filled.
///
/// A recording that ends by itself stays in the slot until it is stopped or its page closes. The lock is held while a
/// recording's writer opens, for a second or more, so starts, stops and releases never wait for it on the async runtime
/// or the event loop. Closed pages are counted separately, so a start in progress notices one without the release
/// waiting.
pub(crate) struct RecordingSlot<R> {
  active: Arc<Mutex<Option<R>>>,
  /// Number of times each window's page closed or reloaded; a start that sees the count change knows its page is gone.
  releases: Arc<Mutex<HashMap<String, u64>>>,
}

impl<R> Clone for RecordingSlot<R> {
  fn clone(&self) -> Self {
    Self {
      active: Arc::clone(&self.active),
      releases: Arc::clone(&self.releases),
    }
  }
}

impl<R> Default for RecordingSlot<R> {
  fn default() -> Self {
    Self {
      active: Arc::new(Mutex::new(None)),
      releases: Arc::new(Mutex::new(HashMap::new())),
    }
  }
}

impl<R: SlotRecording> RecordingSlot<R> {
  /// Returns whether a recording is running, without waiting for the lock.
  ///
  /// A slot held by a start, a stop or a release reads as free, so this only refuses early; `Self::start` checks
  /// again.
  pub(crate) fn is_recording(&self) -> bool {
    let active = match self.active.try_lock() {
      Ok(active) => active,
      Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
      Err(TryLockError::WouldBlock) => return false,
    };

    active.as_ref().is_some_and(|recording| !recording.is_ended())
  }

  /// Returns the number of times `window`'s page closed or reloaded, which a start reads first and passes to
  /// `Self::start`.
  pub(crate) fn count_releases(&self, window: &str) -> u64 {
    self.lock_releases().get(window).copied().unwrap_or_default()
  }

  /// Starts the recording that `open` creates for the page of `window`, makes the world hear `viewport`, and returns
  /// the second value of `open`, such as the file.
  ///
  /// A recording that ended by itself is finished first. `open` runs under the slot's lock, so two starts never take
  /// the same free file name. `released` is the [`Self::count_releases`] of `window` when the start was requested: a
  /// change before `open` refuses the start, and a change during `open` stops the new recording, so no recording
  /// outlives its page.
  ///
  /// # Errors
  ///
  /// Returns an error when a recording is already running, the page has closed, or `open` fails.
  #[cfg(any(windows, test))]
  pub(crate) fn start<T>(
    &self,
    window: &str,
    released: u64,
    world: &WorldState,
    viewport: RenderViewportId,
    open: impl FnOnce() -> TauriResult<(R, T)>,
  ) -> TauriResult<T> {
    // Held until the recording is in place, so two concurrent starts never both pass the check.
    let mut active: MutexGuard<'_, Option<R>> = self.lock();

    if active.as_ref().is_some_and(|recording| !recording.is_ended()) {
      return Err(String::from("A recording runs already"));
    }

    // A recording that ended by itself is finished before the next opens its tap.
    if let Some(ended) = active.take() {
      let _ = ended.stop();
    }

    if self.count_releases(window) != released {
      return Err(String::from(
        "The page that asked for the recording went before it started",
      ));
    }

    let (recording, opened): (R, T) = open()?;

    // The page closed while the writer opened. Its release found the slot held and only counted, so the recording is
    // stopped here.
    if self.count_releases(window) != released {
      drop(active);

      let ended: String = match recording.stop() {
        Ok(outcome) => format!("{} was finished", format_path(&outcome.file)),
        Err(error) => format!("it ended: {error}"),
      };

      return Err(format!(
        "The page that asked for the recording went as it started; {ended}"
      ));
    }

    *active = Some(recording);
    // Pinned under the slot's lock, so a waiting stop unpins afterwards.
    world.lock().pin_listener(Some(viewport));

    Ok(opened)
  }

  /// Stops the recording and finishes its file, also when it ended by itself; the world hears the focused viewport
  /// again.
  ///
  /// # Errors
  ///
  /// Returns an error when the slot is empty or [`SlotRecording::stop`] fails.
  pub(crate) fn stop(&self, world: &WorldState) -> TauriResult<RecordingOutcome> {
    let recording: R = {
      let mut active: MutexGuard<'_, Option<R>> = self.lock();

      world.lock().pin_listener(None);
      active.take().ok_or("No recording runs")?
    };

    recording.stop()
  }

  /// Stops the recording of `window`'s page when the page reloads or the window closes, and logs the outcome.
  ///
  /// It runs on the event loop, so it never waits for the slot: it counts the page as closed first, which a start in
  /// progress checks, and releases a held slot on a separate thread.
  pub(crate) fn release_window(&self, window: &str, world: &WorldState) {
    *self.lock_releases().entry(window.to_owned()).or_default() += 1;

    let released: Option<R> = match self.active.try_lock() {
      Ok(mut active) => Self::take_window(&mut active, window, world),
      Err(TryLockError::Poisoned(poisoned)) => Self::take_window(&mut poisoned.into_inner(), window, world),
      Err(TryLockError::WouldBlock) => return self.release_later(window.to_owned(), world.clone()),
    };

    if let Some(recording) = released {
      Self::finish_released(recording, window.to_owned());
    }
  }

  /// Locks the slot, ignoring a panic of an earlier holder, since the slot is only ever set as a whole.
  fn lock(&self) -> MutexGuard<'_, Option<R>> {
    self.active.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn lock_releases(&self) -> MutexGuard<'_, HashMap<String, u64>> {
    self.releases.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Takes `window`'s recording out of the slot and unpins the world's listener, or returns `None` for another window's
  /// recording.
  fn take_window(active: &mut Option<R>, window: &str, world: &WorldState) -> Option<R> {
    if active
      .as_ref()
      .is_some_and(|recording| recording.get_window() == window)
    {
      world.lock().pin_listener(None);
      active.take()
    } else {
      None
    }
  }

  /// Waits for the held slot on a separate thread, then releases `window`'s recording.
  fn release_later(&self, window: String, world: WorldState) {
    let slot: Self = self.clone();
    let spawned = std::thread::Builder::new()
      .name(String::from("xrf-recording-release"))
      .spawn(move || {
        let released: Option<R> = Self::take_window(&mut slot.lock(), &window, &world);

        if let Some(recording) = released {
          Self::finish(recording, &window);
        }
      });

    if let Err(error) = spawned {
      log::warn!("The recording slot was not released for a window that went: {error}");
    }
  }

  /// Finishes a released recording on a separate thread, so the event loop does not wait for its file.
  fn finish_released(recording: R, window: String) {
    let spawned = std::thread::Builder::new()
      .name(String::from("xrf-recording-release"))
      .spawn(move || Self::finish(recording, &window));

    if let Err(error) = spawned {
      log::warn!("The recording of a window that went was not finished: {error}");
    }
  }

  fn finish(recording: R, window: &str) {
    match recording.stop() {
      Ok(outcome) => log::info!(
        "The recording of window '{window}' finished as the window went: {}",
        format_path(&outcome.file)
      ),
      Err(error) => log::warn!("The recording of window '{window}' ended as the window went: {error}"),
    }
  }
}
