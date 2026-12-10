use sdl3::video::Window;
use xrf_renderer_contract::raw_window_handle::HandleError;
use xrf_renderer_contract::raw_window_handle::HasWindowHandle;
use xrf_renderer_contract::raw_window_handle::WindowHandle;

/// Game window as the renderer host holds it: an SDL window clone that keeps it open.
pub struct PlatformWindowHandle {
  window: Window,
}

impl PlatformWindowHandle {
  pub(crate) fn new(window: Window) -> Self {
    Self { window }
  }
}

impl HasWindowHandle for PlatformWindowHandle {
  fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
    self.window.window_handle()
  }
}
