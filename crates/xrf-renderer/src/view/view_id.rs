use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_core::GraphOwner;

/// A view a frame draws, by its viewport: the viewport's own, which its window shows, or the one its running capture
/// draws through beside it. Each is readied, time sliced, recorded and timed as a view of its own.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum ViewId {
  Own(RenderViewportId),
  Capture(RenderViewportId),
}

impl ViewId {
  pub(crate) fn get_viewport(self) -> RenderViewportId {
    match self {
      Self::Own(viewport) | Self::Capture(viewport) => viewport,
    }
  }

  pub(crate) fn is_capture(self) -> bool {
    matches!(self, Self::Capture(_))
  }

  /// Whose its passes are in a frame's graph: each viewport takes two numbers, its own view's and its capture's.
  pub(crate) fn get_graph_owner(self) -> GraphOwner {
    GraphOwner::View(self.get_viewport().0 * 2 + u32::from(self.is_capture()))
  }
}
