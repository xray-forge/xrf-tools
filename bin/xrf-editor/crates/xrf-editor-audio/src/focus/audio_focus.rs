use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_audio::AudioServer;
use xrf_collections::HashSet;

use crate::settings::AudioSettingsStore;

/// Focused windows of the application, which decide whether the background share of the master volume applies.
#[derive(Default)]
pub struct AudioFocus {
  /// Labels of the focused windows, or `None` before any window reported.
  ///
  /// The application counts as focused until then, so it never starts in the background. A set keeps the state right in
  /// any order of the windows' events.
  focused_windows: Mutex<Option<HashSet<String>>>,
}

impl AudioFocus {
  /// Records the focus of window `label`, and returns whether the application entered or left the background.
  pub fn set_window_focused(&self, label: &str, is_focused: bool) -> bool {
    let mut windows: MutexGuard<'_, Option<HashSet<String>>> = self.lock();
    let was_in_background: bool = Self::is_background(windows.as_ref());
    let focused: &mut HashSet<String> = windows.get_or_insert_default();

    if is_focused {
      focused.insert(label.to_owned());
    } else {
      focused.remove(label);
    }

    Self::is_background(windows.as_ref()) != was_in_background
  }

  /// Returns whether the application is in the background: windows have reported, and none has the focus.
  pub fn is_in_background(&self) -> bool {
    Self::is_background(self.lock().as_ref())
  }

  /// Sets the server's gains from the stored volumes, with the background share applied in the background.
  ///
  /// The focus stays locked while the gains are sent, so concurrent focus and settings changes arrive in order.
  pub fn apply(&self, server: &AudioServer, store: &AudioSettingsStore) {
    let windows: MutexGuard<'_, Option<HashSet<String>>> = self.lock();

    server.set_gains(store.get().get_gains(Self::is_background(windows.as_ref())));
  }

  fn is_background(windows: Option<&HashSet<String>>) -> bool {
    windows.is_some_and(HashSet::is_empty)
  }

  fn lock(&self) -> MutexGuard<'_, Option<HashSet<String>>> {
    self.focused_windows.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
