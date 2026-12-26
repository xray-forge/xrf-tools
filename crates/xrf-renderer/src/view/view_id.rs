use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_core::GraphOwner;

/// View drawn in a frame: a viewport's own, shown in its window, or the one its running capture draws through.
///
/// Each is readied, time sliced, recorded and timed separately.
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

  /// Returns the owner of the view's passes in the frame graph; each viewport has two numbers, for its own view and its
  /// capture.
  pub(crate) fn get_graph_owner(self) -> GraphOwner {
    GraphOwner::View(self.get_viewport().0 * 2 + u32::from(self.is_capture()))
  }
}
