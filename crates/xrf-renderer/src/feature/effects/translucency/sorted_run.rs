use xrf_renderer_contract::VertexLayout;

/// Run of the view's sorted translucent clusters with one layout, drawn by one draw.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SortedRun {
  pub layout: VertexLayout,
  /// First entry in the sorted list and number of entries.
  pub first: u32,
  pub count: u32,
}
