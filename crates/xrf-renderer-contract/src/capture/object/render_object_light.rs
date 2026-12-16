use serde::{Deserialize, Serialize};

/// A studio light on a captured object, standing about its picture rather than the object, so turning the object keeps
/// the light where it was: so far away it lights the whole object alike.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderObjectLight {
  /// Degrees counter-clockwise around the picture the light stands at, zero its right, ninety its top.
  pub angle: f32,
  /// Degrees towards the viewer it is raised from the picture's plane: ninety from the viewer's eye, below zero from
  /// behind the object.
  pub elevation: f32,
  /// Zero for a light switched off.
  pub intensity: f32,
  /// Each channel zero to one.
  pub color: [f32; 3],
}

impl RenderObjectLight {
  /// A light switched off.
  pub const OFF: Self = Self {
    angle: 0.0,
    elevation: 0.0,
    intensity: 0.0,
    color: [1.0; 3],
  };
}
