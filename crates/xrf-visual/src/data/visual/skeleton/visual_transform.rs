use serde::Serialize;
use xrf_math::Vector3d;

use crate::data::visual::skeleton::bind_transform::BindTransform;

/// Transform in renderer space: three basis vectors and a translation.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualTransform {
  pub i: Vector3d,
  pub j: Vector3d,
  pub k: Vector3d,
  pub c: Vector3d,
}

impl VisualTransform {
  /// Floats per transform: the basis, then the translation.
  pub const FLOATS: usize = 12;

  /// Creates the placement of a spawned object as `CGameObject::net_Spawn` does: `setXYZ(o_Angle)` at `o_Position`.
  pub fn of_spawn(position: &Vector3d, angle: &Vector3d) -> Self {
    BindTransform::from_angle(angle, position).to_renderer_space()
  }

  /// Creates the placement of an animated object as `CObjectAnimator::Update` does: `setXYZi(rotation)` at `position`,
  /// both from `COMotion::_Evaluate`.
  pub fn of_motion(position: &Vector3d, rotation: &Vector3d) -> Self {
    BindTransform::from_bind(rotation, position).to_renderer_space()
  }

  /// Returns the transform mirrored through `z`, which converts it between renderer and engine space.
  pub fn mirrored(&self) -> Self {
    BindTransform::from_renderer_space(self).mirrored().to_visual()
  }

  /// Returns the transform as a 4x4 matrix, column by column.
  pub fn to_matrix(&self) -> [f32; 16] {
    let Self { i, j, k, c } = self;

    [
      i.x, i.y, i.z, 0.0, j.x, j.y, j.z, 0.0, k.x, k.y, k.z, 0.0, c.x, c.y, c.z, 1.0,
    ]
  }

  /// Creates a transform from twelve floats, basis then translation.
  pub fn from_floats(floats: &[f32; Self::FLOATS]) -> Self {
    Self {
      i: Vector3d::new(floats[0], floats[1], floats[2]),
      j: Vector3d::new(floats[3], floats[4], floats[5]),
      k: Vector3d::new(floats[6], floats[7], floats[8]),
      c: Vector3d::new(floats[9], floats[10], floats[11]),
    }
  }

  /// Returns the transform as twelve floats, basis then translation.
  pub fn to_floats(&self) -> [f32; Self::FLOATS] {
    let Self { i, j, k, c } = self;

    [i.x, i.y, i.z, j.x, j.y, j.z, k.x, k.y, k.z, c.x, c.y, c.z]
  }

  /// Returns this transform followed by `outer`.
  pub(crate) fn then(&self, outer: &Self) -> Self {
    BindTransform::from_renderer_space(self)
      .then(&BindTransform::from_renderer_space(outer))
      .to_visual()
  }

  /// Returns the inverse of a rigid transform.
  pub(crate) fn inverse(&self) -> Self {
    BindTransform::from_renderer_space(self).inverse().to_visual()
  }

  /// Rotates a vector by the basis, without the translation.
  pub(crate) fn rotate(&self, vector: &Vector3d) -> Vector3d {
    BindTransform::from_renderer_space(self).rotate(vector)
  }

  /// Transforms a point, `transform_tiny`.
  pub fn apply_to_point(&self, point: &Vector3d) -> Vector3d {
    let Self { i, j, k, c } = self;

    Vector3d::new(
      c.x + i.x * point.x + j.x * point.y + k.x * point.z,
      c.y + i.y * point.x + j.y * point.y + k.y * point.z,
      c.z + i.z * point.x + j.z * point.y + k.z * point.z,
    )
  }
}
