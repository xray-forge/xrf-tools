use serde::Serialize;

/// Number of creatures under one effect.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEffectCount {
  /// Name of the effect.
  pub(crate) effect: String,
  pub(crate) creatures: usize,
}
