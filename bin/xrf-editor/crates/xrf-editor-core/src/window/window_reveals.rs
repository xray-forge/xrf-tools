use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tauri::Runtime;
use tauri::webview::WebviewWindow;
use xrf_collections::HashMap;

use crate::window::held_window::HeldWindow;

/// Windows built hidden that wait for their page to show them, by label. Only the first reveal of a window acts, so a
/// reloaded page does nothing.
#[derive(Clone, Default)]
pub struct WindowReveals {
  held: Arc<Mutex<HashMap<String, Box<dyn HeldWindow>>>>,
}

impl WindowReveals {
  /// Longest time a window stays hidden while waiting for its page.
  const TIMEOUT: Duration = Duration::from_secs(1);

  /// Keeps `window` hidden until its page reveals it or `Self::TIMEOUT` passes, so a page that is slow or never starts
  /// still appears.
  pub fn hold<R: Runtime>(&self, window: WebviewWindow<R>) {
    self.hold_for(window.label().to_owned(), Box::new(window), Self::TIMEOUT);
  }

  /// Shows and focuses the window `label`, and returns whether it was still waiting.
  pub fn reveal(&self, label: &str) -> bool {
    let Some(window) = self.take(label) else {
      return false;
    };

    window.reveal();

    true
  }

  /// Keeps `window` hidden under `label` until it is revealed or `timeout` passes.
  pub(crate) fn hold_for(&self, label: String, window: Box<dyn HeldWindow>, timeout: Duration) {
    self.lock().insert(label.clone(), window);

    let reveals: Self = self.clone();
    let waited: String = label.clone();
    let spawned = thread::Builder::new().name("xrf-window-reveal".into()).spawn(move || {
      thread::sleep(timeout);

      if let Some(window) = reveals.take(&waited) {
        log::info!("Revealing window '{waited}' ahead of its page, which has drawn no screen for {timeout:?}");

        window.reveal();
      }
    });

    if let Err(error) = spawned {
      log::error!("Window '{label}' cannot wait for its page, so is revealed now: {error}");

      self.reveal(&label);
    }
  }

  fn take(&self, label: &str) -> Option<Box<dyn HeldWindow>> {
    self.lock().remove(label)
  }

  /// Locks the hidden windows, ignoring poison: an entry is only added or removed whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<String, Box<dyn HeldWindow>>> {
    self.held.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
