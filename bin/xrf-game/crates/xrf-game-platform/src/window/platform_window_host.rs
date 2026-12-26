use std::sync::Arc;

use xrf_renderer_contract::RenderWindowHost;
use xrf_renderer_host::{HostedWindow, OffscreenWindowHost};

use crate::window::platform_window_handle::PlatformWindowHandle;

/// Host that attaches renderer viewports to the game window.
pub enum PlatformWindowHost {
  /// Desktop window, kept open while the renderer may draw into it.
  ///
  /// Drop it on the window's thread once its viewports are detached, as `HostedWindow` requires.
  Desktop(HostedWindow<PlatformWindowHandle>),
  /// Offscreen window, whose frames never reach SDL.
  Offscreen(Arc<OffscreenWindowHost>),
}

impl PlatformWindowHost {
  /// Returns the host for attaching the window's viewports.
  pub fn get_host(&self) -> Arc<dyn RenderWindowHost> {
    match self {
      Self::Desktop(hosted) => hosted.get_host(),
      Self::Offscreen(host) => Arc::clone(host) as Arc<dyn RenderWindowHost>,
    }
  }
}
