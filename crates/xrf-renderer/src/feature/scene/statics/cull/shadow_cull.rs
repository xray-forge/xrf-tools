/// What a shadow view's cull keeps (`ShadowCulls::add`): a sun cascade's casters, a light face's, kept while its casters
/// are unchanged, the top-down water map's water, or the movable rows drawn into a sun cascade each frame. All but the
/// last skip movable rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCull {
  Cascade,
  LightFace,
  Water,
  Movable,
}

impl ShadowCull {
  /// A view keeping only the trees whose shadows can fall in the camera's view (`VIEW_RECEIVED`).
  pub(crate) const RECEIVED: u32 = 1;
  /// A view casting its trees at their finest band and dropping nothing too small for the camera (`VIEW_FINEST`).
  pub(crate) const FINEST: u32 = 2;
  /// A view keeping its water alone (`VIEW_WATER`).
  pub(crate) const WATER: u32 = 4;
  /// A view keeping the movable rows alone (`VIEW_MOVABLE`).
  pub(crate) const MOVABLE: u32 = 8;

  /// The flags a view of this kind is culled with, as `static/cull`'s `VIEW_*` reads them.
  pub(crate) const fn get_flags(self) -> u32 {
    match self {
      Self::Cascade => 0,
      Self::LightFace => Self::FINEST,
      Self::Water => Self::WATER,
      Self::Movable => Self::MOVABLE,
    }
  }
}
