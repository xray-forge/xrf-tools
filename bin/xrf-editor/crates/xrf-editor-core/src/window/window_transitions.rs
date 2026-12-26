#![cfg_attr(
  windows,
  expect(
    unsafe_code,
    reason = "sets a window's DWM attribute through Win32, which has no safe binding"
  )
)]

use tauri::Runtime;
use tauri::webview::WebviewWindow;

/// Switch for the animations Windows plays when a window shows, hides, maximizes or minimizes.
///
/// When a maximized window is shown, its page would slide up to 20 px off its place for a quarter of a second. A held
/// window is therefore shown with animations off, and they are enabled again right after.
pub(crate) struct WindowTransitions;

impl WindowTransitions {
  /// Win32 `BOOL` value that forces a window's animations off.
  const FORCED_OFF: i32 = 1;

  /// Win32 `BOOL` value that returns a window's animations to the system setting.
  const SYSTEM_SET: i32 = 0;

  /// Stops the animations of `window` until [`Self::enable`].
  pub(super) fn disable<R: Runtime>(window: &WebviewWindow<R>) {
    Self::force_disabled(window, Self::FORCED_OFF);
  }

  /// Enables the animations of `window` again.
  pub(super) fn enable<R: Runtime>(window: &WebviewWindow<R>) {
    Self::force_disabled(window, Self::SYSTEM_SET);
  }

  /// Sets DWM's forced-off flag of `window` to [`Self::FORCED_OFF`] or [`Self::SYSTEM_SET`].
  #[cfg(windows)]
  fn force_disabled<R: Runtime>(window: &WebviewWindow<R>, value: i32) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute};

    let hwnd: HWND = match window.hwnd() {
      Ok(hwnd) => hwnd,
      Err(error) => {
        log::warn!(
          "Failed to read the handle of window '{}' to set its animations: {error}",
          window.label()
        );

        return;
      }
    };

    // SAFETY: `hwnd` is the live window's own handle, and the attribute is read as a `BOOL` of the size given.
    let result: windows::core::Result<()> = unsafe {
      DwmSetWindowAttribute(
        hwnd,
        DWMWA_TRANSITIONS_FORCEDISABLED,
        std::ptr::from_ref(&value).cast(),
        size_of::<i32>() as u32,
      )
    };

    if let Err(error) = result {
      log::warn!("Failed to set the animations of window '{}': {error}", window.label());
    }
  }

  /// Does nothing: only Windows animates windows this way.
  #[cfg(not(windows))]
  fn force_disabled<R: Runtime>(_window: &WebviewWindow<R>, _value: i32) {}
}
