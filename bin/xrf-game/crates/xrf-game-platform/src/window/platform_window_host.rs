use std::sync::Arc;

use xrf_renderer_contract::RenderWindowHost;
use xrf_renderer_host::{HostedWindow, OffscreenWindowHost};

use crate::window::platform_window_handle::PlatformWindowHandle;

/// The game window as renderer viewports are attached to it.
pub enum PlatformWindowHost {
  /// A desktop window, kept open while the renderer may draw into it: drop it on the window's thread once its viewports
  /// are detached, as `HostedWindow` requires.
  Desktop(HostedWindow<PlatformWindowHandle>),
  /// An offscreen window, which the renderer draws nothing of SDL's for.
  Offscreen(Arc<OffscreenWindowHost>),
}

impl PlatformWindowHost {
  /// Returns the host to attach the window's viewports with.
  pub fn get_host(&self) -> Arc<dyn RenderWindowHost> {
    match self {
      Self::Desktop(hosted) => hosted.get_host(),
      Self::Offscreen(host) => Arc::clone(host) as Arc<dyn RenderWindowHost>,
    }
  }
}
