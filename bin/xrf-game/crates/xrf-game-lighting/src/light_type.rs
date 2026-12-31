use xrf_game_definition::DefinitionChoice;
use xrf_visual::LightKind;

/// Type of a light, by the directions it shines in from its place.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
pub enum LightType {
  /// All around.
  Point,
  /// Into a cone along the third axis of its bone.
  Spot,
}

impl From<LightKind> for LightType {
  fn from(kind: LightKind) -> Self {
    match kind {
      LightKind::Point => Self::Point,
      LightKind::Spot => Self::Spot,
    }
  }
}

impl From<LightType> for LightKind {
  fn from(r#type: LightType) -> Self {
    match r#type {
      LightType::Point => Self::Point,
      LightType::Spot => Self::Spot,
    }
  }
}
