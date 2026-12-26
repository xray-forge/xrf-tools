use std::num::NonZeroIsize;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use tauri::Runtime;
use tauri::webview::WebviewWindow;
use xrf_collections::HashMap;

/// Native handles of the windows that can host a native viewport, by label: `HWND` on Windows, `NSWindow` on macOS.
///
/// A handle must be read on the main thread, so it is recorded when the window is built and commands look it up by
/// label.
#[derive(Default)]
pub struct WindowHandles {
  handles: RwLock<HashMap<String, NonZeroIsize>>,
}

impl WindowHandles {
  /// Records the native handle of a built window; does nothing on platforms without native viewports.
  pub fn register<R: Runtime>(&self, window: &WebviewWindow<R>) {
    let Some(read) = Self::read_native_handle(window) else {
      return;
    };

    match read.ok().and_then(NonZeroIsize::new) {
      Some(handle) => {
        self.write().insert(window.label().to_string(), handle);
      }
      None => log::error!(
        "Window '{}' has no native handle, so it cannot host a native viewport",
        window.label()
      ),
    }
  }

  /// Removes a destroyed window, so no viewport attaches to a dead handle.
  pub fn forget(&self, label: &str) {
    self.write().remove(label);
  }

  /// Returns the native handle of the window `label`, or `None` when it was never built or is gone.
  pub fn get(&self, label: &str) -> Option<NonZeroIsize> {
    self.read().get(label).copied()
  }

  /// Locks the handles for reading, ignoring poison: an entry is only added or removed whole.
  fn read(&self) -> RwLockReadGuard<'_, HashMap<String, NonZeroIsize>> {
    self.handles.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write(&self) -> RwLockWriteGuard<'_, HashMap<String, NonZeroIsize>> {
    self.handles.write().unwrap_or_else(PoisonError::into_inner)
  }

  #[cfg(windows)]
  fn read_native_handle<R: Runtime>(window: &WebviewWindow<R>) -> Option<tauri::Result<isize>> {
    Some(window.hwnd().map(|hwnd| hwnd.0 as isize))
  }

  /// Reads the handle of the window rather than its content view, which wry replaces after the window is built.
  #[cfg(target_os = "macos")]
  fn read_native_handle<R: Runtime>(window: &WebviewWindow<R>) -> Option<tauri::Result<isize>> {
    Some(window.ns_window().map(|ns_window| ns_window as isize))
  }

  #[cfg(not(any(windows, target_os = "macos")))]
  fn read_native_handle<R: Runtime>(_window: &WebviewWindow<R>) -> Option<tauri::Result<isize>> {
    None
  }
}
