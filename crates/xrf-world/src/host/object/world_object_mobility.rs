use xrf_renderer::StaticModelMobility;

/// Hosted object mobility. A static object whose transform changes is removed and re-placed, invalidating scene caches;
/// a movable one takes per-frame transform updates without touching them. Changing mobility re-places the object.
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
