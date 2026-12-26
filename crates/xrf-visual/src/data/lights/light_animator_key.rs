use serde::Serialize;

/// One key of a colour animation, with channels in `[0, 255]`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LightAnimatorKey {
  /// Signed engine frame, which can be negative.
  pub frame: i32,
  pub color: [f32; 3],
}
