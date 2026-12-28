use serde::{Deserialize, Serialize};

use crate::vector_3d::Vector3d;

/// Cylinder, the engine's `Fcylinder`: centre, axis direction, full height along the axis, and radius.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cylinder {
  pub center: Vector3d,
  pub direction: Vector3d,
  pub height: f32,
  pub radius: f32,
}

impl Cylinder {
  /// Size of two vectors and two `f32`s.
  pub const SERIALIZED_SIZE: u64 = 32;
}
