use xrf_renderer::StaticModelMobility;

/// Whether a fed object is static or movable. A static one whose transform changes is taken out and stood again where
/// it now stands, which redraws every cache of the scene it stood in; a movable one takes a transform update where it
/// stands, every frame if need be, without touching them. A change of mobility stands the object again.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WorldObjectMobility {
  #[default]
  Static,
  Movable,
}

impl From<WorldObjectMobility> for StaticModelMobility {
  fn from(mobility: WorldObjectMobility) -> Self {
    match mobility {
      WorldObjectMobility::Static => Self::Static,
      WorldObjectMobility::Movable => Self::Movable,
    }
  }
}
