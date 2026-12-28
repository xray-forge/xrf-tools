use serde::{Deserialize, Serialize};

use crate::vector_3d::Vector3d;

/// Sphere, the engine's `Fsphere`: centre `P` and radius `R`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sphere {
  pub center: Vector3d,
  pub radius: f32,
}

impl Sphere {
  /// Size of a centre and a radius, four `f32`s.
  pub const SERIALIZED_SIZE: u64 = 16;
}
