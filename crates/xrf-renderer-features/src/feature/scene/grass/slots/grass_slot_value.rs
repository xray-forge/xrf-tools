use xrf_renderer_contract::RenderDebugView;

/// Stored light value of a grass slot that a debug view shows over the ground, numbered as in
/// `shaders/grass/slot_light.wgsl`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum GrassSlotValue {
  /// Sun.
  Sun = 0,
  /// Sky light.
  SkyVisibility = 1,
  /// Lamps' light, as one colour.
  Light = 2,
}

impl GrassSlotValue {
  /// Returns the value `view` shows, or `None` for a view without slots.
  pub fn of(view: RenderDebugView) -> Option<Self> {
    match view {
      RenderDebugView::GrassSun => Some(Self::Sun),
      RenderDebugView::GrassSkyVisibility => Some(Self::SkyVisibility),
      RenderDebugView::GrassLight => Some(Self::Light),
      _ => None,
    }
  }
}
