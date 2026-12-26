#![expect(
  unsafe_code,
  reason = "its constructor takes the window's lifetime as the caller's promise, which the hosts' unsafe contract rests on"
)]

use std::num::NonZeroIsize;
use std::sync::Arc;

use xrf_renderer_contract::RenderWindowHost;

#[cfg(target_os = "macos")]
use crate::window_host::macos_window_host::MacosWindowHost;
#[cfg(windows)]
use crate::window_host::win32_window_host::Win32WindowHost;

/// Builder of the platform's window host from a native window handle.
pub struct WindowHostBuilder {
  handle: NonZeroIsize,
  is_low_latency: bool,
}

impl WindowHostBuilder {
  /// Creates a builder for a native window: `handle` is its `HWND` on Windows, or its `NSWindow` on macOS.
  ///
  /// # Safety
  ///
  /// `handle` must name a live window of this process, kept alive until the render thread has handled the detach of
  /// every viewport drawn into the built host.
  pub unsafe fn new(handle: NonZeroIsize) -> Self {
    Self {
      handle,
      is_low_latency: false,
    }
  }

  /// Returns the builder with frames that wait for the window's image before they read their cameras
  /// (`RenderWindowHost::is_low_latency`).
  pub fn with_low_latency(self) -> Self {
    Self {
      is_low_latency: true,
      ..self
    }
  }

  /// Builds the host of the `HWND` window.
  ///
  /// # Errors
  ///
  /// Never returns an error on Windows; the signature is shared across platforms.
  #[cfg(windows)]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    Ok(Arc::new(Win32WindowHost::new(self.handle, self.is_low_latency)))
  }

  /// Builds the host of the `NSWindow`, placing its renderer view under the window's other views.
  ///
  /// # Errors
  ///
  /// Returns an error off the main thread, or for a window without a content view.
  #[cfg(target_os = "macos")]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    Ok(Arc::new(MacosWindowHost::attach(self.handle, self.is_low_latency)?))
  }

  /// Fails, since this platform has no native viewports.
  ///
  /// # Errors
  ///
  /// Always returns an error.
  #[cfg(not(any(windows, target_os = "macos")))]
  pub fn build(self) -> Result<Arc<dyn RenderWindowHost>, String> {
    // todo: Host native viewports on Linux, from a window's X11 or Wayland handles.
    Err("Native viewports are drawn on Windows and macOS only".to_string())
  }
}
