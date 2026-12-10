#![expect(unsafe_code, reason = "lends a made-up window handle, which no test presents into")]

#[cfg(windows)]
use std::num::NonZeroIsize;
#[cfg(target_os = "macos")]
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
#[cfg(target_os = "macos")]
use xrf_renderer_contract::RenderWindowHost;
use xrf_renderer_contract::raw_window_handle::AppKitWindowHandle;
use xrf_renderer_contract::raw_window_handle::HandleError;
use xrf_renderer_contract::raw_window_handle::HasWindowHandle;
use xrf_renderer_contract::raw_window_handle::RawWindowHandle;
use xrf_renderer_contract::raw_window_handle::WebWindowHandle;
#[cfg(windows)]
use xrf_renderer_contract::raw_window_handle::Win32WindowHandle;
use xrf_renderer_contract::raw_window_handle::WindowHandle;

use crate::window_host::hosted_window::HostedWindow;

struct FakeWindow {
  raw: RawWindowHandle,
  dropped: Arc<AtomicBool>,
}

#[cfg(windows)]
impl FakeWindow {
  fn win32(dropped: &Arc<AtomicBool>) -> Self {
    Self {
      raw: RawWindowHandle::Win32(Win32WindowHandle::new(NonZeroIsize::new(0x1234).expect("non-zero"))),
      dropped: Arc::clone(dropped),
    }
  }
}

impl HasWindowHandle for FakeWindow {
  fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
    // SAFETY: the handle names no window, and no test asks a host for its surface.
    Ok(unsafe { WindowHandle::borrow_raw(self.raw) })
  }
}

impl Drop for FakeWindow {
  fn drop(&mut self) {
    self.dropped.store(true, Ordering::Release);
  }
}

#[cfg(windows)]
#[test]
fn hosts_the_window_its_handle_names() {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let window: HostedWindow<FakeWindow> = HostedWindow::new(FakeWindow::win32(&dropped)).expect("a Win32 handle hosts");

  assert_eq!(window.get_host().get_key(), 0x1234);
  assert_eq!(window.get_host().get_key(), window.get_host().get_key());
}

#[cfg(windows)]
#[test]
fn drops_the_window_once_no_host_is_left() {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let window: HostedWindow<FakeWindow> = HostedWindow::new(FakeWindow::win32(&dropped)).expect("a Win32 handle hosts");

  drop(window.get_host());
  drop(window);

  assert!(dropped.load(Ordering::Acquire));
}

#[cfg(windows)]
#[test]
fn keeps_the_window_while_a_host_is_held() {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let window: HostedWindow<FakeWindow> = HostedWindow::new(FakeWindow::win32(&dropped)).expect("a Win32 handle hosts");
  let host: Arc<dyn RenderWindowHost> = window.get_host();

  drop(window);

  assert!(!dropped.load(Ordering::Acquire));

  // The window stays leaked once the host goes too: nothing is left to drop it on its own thread.
  drop(host);

  assert!(!dropped.load(Ordering::Acquire));
}

/// Tests run off the main thread, where AppKit may not be asked about a view.
#[cfg(target_os = "macos")]
#[test]
fn refuses_a_window_off_the_main_thread_without_reading_its_view() {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let window: FakeWindow = FakeWindow {
    raw: RawWindowHandle::AppKit(AppKitWindowHandle::new(NonNull::dangling())),
    dropped: Arc::clone(&dropped),
  };

  assert!(HostedWindow::new(window).is_err_and(|error| error.contains("main thread")));
  assert!(dropped.load(Ordering::Acquire));
}

#[test]
fn refuses_a_handle_of_another_platform() {
  let dropped: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let window: FakeWindow = FakeWindow {
    raw: RawWindowHandle::Web(WebWindowHandle::new(1)),
    dropped: Arc::clone(&dropped),
  };

  assert!(HostedWindow::new(window).is_err());
  assert!(dropped.load(Ordering::Acquire));
}
