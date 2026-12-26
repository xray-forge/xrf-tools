/// Casters a shadow view's cull keeps (`ShadowCulls::add`): a sun cascade's, a light face's, the water of the top-down
/// water map, or the movable rows drawn into a sun cascade each frame. All but the last skip movable rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCull {
  Cascade,
  LightFace,
  Water,
  Movable,
}

impl ShadowCull {
  /// Keeps only the trees whose shadows can fall in the camera's view (`VIEW_RECEIVED`).
  pub(crate) const RECEIVED: u32 = 1;
  /// Casts trees at their finest band and keeps what is too small for the camera (`VIEW_FINEST`).
  pub(crate) const FINEST: u32 = 2;
  /// Keeps only water (`VIEW_WATER`).
  pub(crate) const WATER: u32 = 4;
  /// Keeps only movable rows (`VIEW_MOVABLE`).
  pub(crate) const MOVABLE: u32 = 8;

  /// Returns the flags of a view of this kind, as the `VIEW_*` constants of `static/cull` define them.
  pub(crate) const fn get_flags(self) -> u32 {
    match self {
      Self::Cascade => 0,
      Self::LightFace => Self::FINEST,
      Self::Water => Self::WATER,
      Self::Movable => Self::MOVABLE,
    }
  }
}
