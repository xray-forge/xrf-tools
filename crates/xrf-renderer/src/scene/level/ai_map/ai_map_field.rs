use xrf_renderer_contract::RenderDebugView;

/// AI map node value a debug view shows over the ground, numbered as in `shaders/ai_map/node_field.wgsl`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub(crate) enum AiMapField {
  /// Mean of the four covers from standing height.
  HighCover = 0,
  /// Mean of the four covers from crouching height.
  LowCover = 1,
  /// Number of missing neighbours, out of four.
  Links = 2,
}

impl AiMapField {
  /// Returns the field `view` shows, or `None` for a view without AI map nodes.
  pub(crate) fn of(view: RenderDebugView) -> Option<Self> {
    match view {
      RenderDebugView::AiHighCover => Some(Self::HighCover),
      RenderDebugView::AiLowCover => Some(Self::LowCover),
      RenderDebugView::AiLinks => Some(Self::Links),
      _ => None,
    }
  }
}
