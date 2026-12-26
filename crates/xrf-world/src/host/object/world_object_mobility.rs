use xrf_renderer_contract::StaticModelMobility;

/// Mobility of a hosted object; changing it re-places the object.
///
/// A static object is removed and re-placed when its transform changes, which invalidates scene caches. A movable one
/// takes transform updates each frame without touching them. A first-person one does too, with its transform relative
/// to the eye; it is drawn through the camera's first-person lens and takes no lighting estimate.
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
