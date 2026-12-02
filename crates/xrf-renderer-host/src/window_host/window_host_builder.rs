#![expect(
  unsafe_code,
  reason = "its constructor takes the window's lifetime as the caller's promise, which the hosts' unsafe contract rests on"
)]

use std::num::NonZeroIsize;
use std::sync::Arc;

use xrf_renderer::RenderWindowHost;

#[cfg(target_os = "macos")]
use crate::window_host::macos_window_host::MacosWindowHost;
#[cfg(windows)]
use crate::window_host::win32_window_host::Win32WindowHost;

/// Builds the platform's viewport host from a native window handle.
pub struct WindowHostBuilder {
  handle: NonZeroIsize,
}

impl WindowHostBuilder {
  /// Creates a builder for the native window `handle`: its `HWND` on Windows, its `NSWindow` on macOS.
  ///
  /// # Safety
  ///
  /// `handle` names a live window of this process, kept alive until the render thread handled the detach of every
  /// viewport drawn into the built host.
  pub unsafe fn new(handle: NonZeroIsize) -> Self {
    Self { handle }
  }

  /// Builds the host of the `HWND` window.
  ///
  /// # Errors
  ///
  /// Never on Windows; the signature is shared across platforms.
  #[cfg(windows)]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    Ok(Arc::new(Win32WindowHost::new(self.handle)))
  }

  /// Builds the host of the `NSWindow`, placing its renderer view under the window's other views.
  ///
  /// # Errors
  ///
  /// Returns why the window cannot be drawn in, as `MacosWindowHost::attach` does.
  #[cfg(target_os = "macos")]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    Ok(Arc::new(MacosWindowHost::attach(self.handle)?))
  }

  /// Returns no host, since this platform has no native viewports.
  ///
  /// # Errors
  ///
  /// Always.
  #[cfg(not(any(windows, target_os = "macos")))]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    // todo: Host native viewports on Linux, from a window's X11 or Wayland handles.
    Err("Native viewports are drawn on Windows and macOS only".to_string())
  }
}
