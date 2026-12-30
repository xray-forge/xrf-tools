use serde::Serialize;

/// Amount that a hit adds to an attribute of its target.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAttributeGain {
  /// Name of the attribute.
  pub(crate) attribute: String,
  pub(crate) amount: f32,
}
