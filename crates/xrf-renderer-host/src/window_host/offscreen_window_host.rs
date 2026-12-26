#![expect(
  unsafe_code,
  reason = "implements the renderer's unsafe window-host contract for a window that names none"
)]

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use xrf_renderer_contract::{RenderWindowHost, SurfaceTargetUnsafe};

/// Window shown on no screen, whose viewports are drawn at its size and seen only in captures.
///
/// Its frames keep the background frame rate limit, like those of any window nobody sees.
pub struct OffscreenWindowHost {
  key: u64,
  width: AtomicU32,
  height: AtomicU32,
}

impl OffscreenWindowHost {
  /// Bit set in every key, which no native window's address has on any supported platform.
  const KEY_BIT: u64 = 1 << 63;

  /// Creates a window of `width` by `height` pixels; one of zero size draws no frame, for a host that only captures.
  pub fn new(width: u32, height: u32) -> Self {
    static NEXT: AtomicU64 = AtomicU64::new(1);

    Self {
      key: Self::KEY_BIT | NEXT.fetch_add(1, Ordering::Relaxed),
      width: AtomicU32::new(width),
      height: AtomicU32::new(height),
    }
  }

  /// Resizes the window to `width` by `height` pixels from its next frame on.
  pub fn set_size(&self, width: u32, height: u32) {
    self.width.store(width, Ordering::Relaxed);
    self.height.store(height, Ordering::Relaxed);
  }
}

// SAFETY: it returns no surface target, so nothing is presented into a window that could end.
unsafe impl RenderWindowHost for OffscreenWindowHost {
  fn get_key(&self) -> u64 {
    self.key
  }

  fn get_surface_target(&self) -> Option<SurfaceTargetUnsafe> {
    None
  }

  fn get_client_size(&self) -> (u32, u32) {
    (self.width.load(Ordering::Relaxed), self.height.load(Ordering::Relaxed))
  }

  fn is_hidden(&self) -> bool {
    false
  }
}
