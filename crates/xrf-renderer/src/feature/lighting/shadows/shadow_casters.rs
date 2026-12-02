use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// Subset of static scene casters a shadow draw takes: all, the static ones (all but trees), the swaying ones (trees),
/// or the movable models drawn every frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasters {
  All,
  /// Casters that do not sway in the wind; the cull filling the list separates movable ones.
  Static,
  Swaying,
  Movable,
}

impl ShadowCasters {
  /// Whether it draws the casters of a layout.
  pub(crate) fn has(self, layout: StaticLayout) -> bool {
    match self {
      Self::All => true,
      Self::Static => layout != StaticLayout::Tree,
      Self::Swaying => layout == StaticLayout::Tree,
      Self::Movable => layout == StaticLayout::Model,
    }
  }
}
