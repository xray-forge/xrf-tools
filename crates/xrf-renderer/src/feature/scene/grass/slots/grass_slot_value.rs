use xrf_renderer_contract::RenderDebugView;

/// Stored light value of a detail slot that a debug view shows over the ground, numbered as in
/// `shaders/grass/slot_light.wgsl`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub(crate) enum GrassSlotValue {
  /// `c_dir`, the sun.
  Sun = 0,
  /// `c_hemi`, the hemisphere.
  Hemi = 1,
  /// `c_r`, `c_g` and `c_b`, the lamps' light, as one colour.
  Light = 2,
}

impl GrassSlotValue {
  /// Returns the value `view` shows, or `None` for a view without slots.
  pub(crate) fn of(view: RenderDebugView) -> Option<Self> {
    match view {
      RenderDebugView::DetailSun => Some(Self::Sun),
      RenderDebugView::DetailHemi => Some(Self::Hemi),
      RenderDebugView::DetailLight => Some(Self::Light),
      _ => None,
    }
  }
}
