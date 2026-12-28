use serde::{Deserialize, Serialize};

use crate::vector_3d::Vector3d;

/// Oriented box, the engine's `Fobb`: a rotation, a centre, and half the size along each of its own axes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Obb {
  /// `m_rotate`, an `Fmatrix33` whose rows are the box's axes.
  pub rotation: [Vector3d; 3],
  /// `m_translate`.
  pub center: Vector3d,
  /// `m_halfsize`.
  pub half_extents: Vector3d,
}

impl Obb {
  /// Size of a 3x3 rotation and two vectors, fifteen `f32`s.
  pub const SERIALIZED_SIZE: u64 = 60;
}
