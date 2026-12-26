use sdl3::video::Window;
use xrf_renderer_contract::raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

/// Clone of the game's SDL window held by the renderer host, which keeps the window open.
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
