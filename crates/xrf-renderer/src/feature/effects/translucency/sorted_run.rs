use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// A run of the view's sorted translucent clusters alike in layout, which one draw with their layout's program takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SortedRun {
  pub layout: StaticLayout,
  /// The first of its entries in the sorted list, and how many.
  pub first: u32,
  pub count: u32,
}
