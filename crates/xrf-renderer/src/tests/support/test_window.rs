#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract for a window that names none"
)]

use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent, RenderWindowHost};

/// Window without a screen, drawn only for its captures.
pub(crate) struct OffscreenWindow;

impl OffscreenWindow {
  /// Client size in pixels.
  pub(crate) const SIZE: (u32, u32) = (640, 360);
}

// SAFETY: it names no window to present into.
unsafe impl RenderWindowHost for OffscreenWindow {
  fn get_key(&self) -> u64 {
    2
  }

  fn get_surface_target(&self) -> Option<wgpu::SurfaceTargetUnsafe> {
    None
  }

  fn get_client_size(&self) -> (u32, u32) {
    Self::SIZE
  }

  fn is_hidden(&self) -> bool {
    false
  }
}

/// Page of a viewport that stays open and ignores what it is sent.
pub(crate) struct NullEventSink;

impl RenderEventSink for NullEventSink {
  fn send(&self, _: RenderViewportEvent) -> bool {
    true
  }
}
