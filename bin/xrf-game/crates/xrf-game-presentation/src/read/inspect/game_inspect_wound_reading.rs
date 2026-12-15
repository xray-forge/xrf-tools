use serde::Serialize;
use xrf_game_health::CreatureWound;

/// An inspected creature's open wound as agents read it. A view because the health crate has no serde.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectWoundReading<'a> {
  /// Bone struck, as X-Ray names it; null for a hit on no bone.
  pub(crate) bone: Option<&'a str>,
  /// Size of every kind together, which the creature bleeds by.
  pub(crate) size: f32,
}

impl<'a> GameInspectWoundReading<'a> {
  /// Creates the reading of `wound`.
  pub(crate) fn of(wound: &'a CreatureWound) -> Self {
    Self {
      bone: wound.bone.as_deref(),
      size: wound.get_size(),
    }
  }
}
