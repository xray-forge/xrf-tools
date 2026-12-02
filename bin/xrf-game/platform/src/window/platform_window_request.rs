use crate::window::platform_size::PlatformSize;
use crate::window::platform_window_mode::PlatformWindowMode;

/// Window to open.
#[derive(Clone, Debug)]
pub struct PlatformWindowRequest {
  pub title: String,
  /// Windowed size in display logical units: device pixels divided by scale.
  pub size: PlatformSize,
  pub mode: PlatformWindowMode,
}
