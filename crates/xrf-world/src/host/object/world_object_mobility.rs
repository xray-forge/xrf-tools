use xrf_renderer_contract::StaticModelMobility;

/// Hosted object mobility. A static object whose transform changes is removed and re-placed, invalidating scene caches;
/// a movable one takes per-frame transform updates without touching them. A first-person one moves as a movable one
/// does, its transform from the eye rather than the world, drawn through the camera's first-person lens and lit by no
/// estimate. Changing mobility re-places the object.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WorldObjectMobility {
  #[default]
  Static,
  Movable,
  FirstPerson,
}

impl From<WorldObjectMobility> for StaticModelMobility {
  fn from(mobility: WorldObjectMobility) -> Self {
    match mobility {
      WorldObjectMobility::Static => Self::Static,
      WorldObjectMobility::Movable => Self::Movable,
      WorldObjectMobility::FirstPerson => Self::FirstPerson,
    }
  }
}
