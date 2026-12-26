use xrf_renderer_contract::RenderDebugView;

/// Output of the sun and the lamps into the light target, numbered as in `shaders/common/camera.wgsl`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub(crate) enum LightView {
  /// Normal lighting.
  Light = 0,
  /// The sun writes its cascade, counted from one, and how much of it reaches; the lamps write nothing.
  Cascades = 1,
  /// The lamps write the light count of their cluster; the sun writes nothing.
  LightsPerCluster = 2,
  /// Neither writes, leaving the target to the overdraw or quad overdraw count.
  Overdraw = 3,
}

impl LightView {
  /// Returns the light output for a debug view.
  pub(crate) fn of(view: RenderDebugView) -> Self {
    match view {
      RenderDebugView::Cascades => Self::Cascades,
      RenderDebugView::LightsPerCluster => Self::LightsPerCluster,
      RenderDebugView::Overdraw | RenderDebugView::QuadOverdraw => Self::Overdraw,
      _ => Self::Light,
    }
  }
}
