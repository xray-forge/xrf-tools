use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// Which of the static scene's casters a shadow draw draws of what its list holds: all of them, those that do not sway
/// (everything but the trees), those that sway (the trees), or the movable spawned models drawn every frame, which a
/// cull of the movable rows listed alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasters {
  All,
  /// Those that do not sway: "fixed" against the wind, not against a transform update, which the cull filling the
  /// list decides by mobility.
  Fixed,
  Swaying,
  Movable,
}

impl ShadowCasters {
  /// Whether it draws the casters of a layout.
  pub(crate) fn has(self, layout: StaticLayout) -> bool {
    match self {
      Self::All => true,
      Self::Fixed => layout != StaticLayout::Tree,
      Self::Swaying => layout == StaticLayout::Tree,
      Self::Movable => layout == StaticLayout::Model,
    }
  }
}
