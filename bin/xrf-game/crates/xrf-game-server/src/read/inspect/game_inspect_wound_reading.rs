use serde::Serialize;
use xrf_game_health::CreatureWound;

/// Open wound of an inspected creature, as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectWoundReading<'a> {
  /// Bone hit, as X-Ray names it; null for a hit on no bone.
  pub(crate) bone: Option<&'a str>,
  /// Total size over every kind of damage, which sets its bleeding.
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
