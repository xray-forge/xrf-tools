#![expect(
  unsafe_code,
  reason = "builds a host over the window it owns, kept alive while any host of it is held, as the builder requires"
)]

use std::mem::ManuallyDrop;
use std::num::NonZeroIsize;
use std::ops::Deref;
use std::sync::Arc;

use xrf_renderer_contract::RenderWindowHost;
use xrf_renderer_contract::raw_window_handle::HasWindowHandle;
use xrf_renderer_contract::raw_window_handle::RawWindowHandle;

#[cfg(target_os = "macos")]
use crate::window_host::macos_window_host::MacosWindowHost;
use crate::window_host::window_host_builder::WindowHostBuilder;

/// Owned window viewports draw into, kept alive while the render thread may present into it. Drop it on the window's
/// thread after `RenderQueue::wait_handled` confirms every viewport detached; dropping it while a host is held leaks
/// the window and logs. Its host is low latency (`RenderWindowHost::is_low_latency`).
pub struct HostedWindow<W: HasWindowHandle> {
  window: ManuallyDrop<W>,
  host: Arc<dyn RenderWindowHost>,
}

impl<W: HasWindowHandle> HostedWindow<W> {
  /// Wraps `window`, reading its native handle once.
  ///
  /// # Errors
  ///
  /// Returns why the window cannot be drawn in: its handle is unavailable, its platform unsupported, or on macOS the
  /// calling thread not the main one.
  pub fn new(window: W) -> Result<Self, String> {
    let host: Arc<dyn RenderWindowHost> = Self::create_host(&window)?;

    Ok(Self {
      window: ManuallyDrop::new(window),
      host,
    })
  }

  /// Returns the host to attach this window's viewports with.
  pub fn get_host(&self) -> Arc<dyn RenderWindowHost> {
    Arc::clone(&self.host)
  }

  fn create_host(window: &W) -> Result<Arc<dyn RenderWindowHost>, String> {
    let handle: NonZeroIsize = Self::read_handle(window)?;

    // SAFETY: the window this handle names is owned by the value being made, which drops it only once no host of it is
    // left, so it lives past the detach of every viewport drawn into it. Nothing else draws in it, so its frames wait
    // for its image before reading their cameras.
    unsafe { WindowHostBuilder::new(handle) }.with_low_latency().build()
  }

  /// Reads the handle `WindowHostBuilder` takes on this platform out of the one `window` lends.
  fn read_handle(window: &W) -> Result<NonZeroIsize, String> {
    match window
      .window_handle()
      .map_err(|error| format!("The window's handle is not available: {error}"))?
      .as_raw()
    {
      #[cfg(windows)]
      RawWindowHandle::Win32(handle) => Ok(handle.hwnd),
      // SAFETY: the view is of the window lending it, which is borrowed here and so alive.
      #[cfg(target_os = "macos")]
      RawWindowHandle::AppKit(handle) => unsafe { MacosWindowHost::find_window(handle.ns_view) },
      other => Err(format!("No window is drawn in through {other:?} on this platform")),
    }
  }
}

impl<W: HasWindowHandle> Deref for HostedWindow<W> {
  type Target = W;

  fn deref(&self) -> &W {
    &self.window
  }
}

impl<W: HasWindowHandle> Drop for HostedWindow<W> {
  fn drop(&mut self) {
    // Only this value hands out hosts, so being the last holder is final: no host can come back to present into the
    // window. `get_mut` also sees what the render thread did before it let the last one go, which a count does not.
    if Arc::get_mut(&mut self.host).is_none() {
      log::error!("A window was let go while the renderer may still draw into it, so it is kept open until exit");

      return;
    }

    // SAFETY: the window is dropped once, here, and never read after.
    unsafe { ManuallyDrop::drop(&mut self.window) };
  }
}
