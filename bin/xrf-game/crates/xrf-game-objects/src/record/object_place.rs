use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_math::glam::{Mat3, Quat, Vec3};
use xrf_math::libm;

/// Object place in engine space: position, facing, graph level and game vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectPlace {
  pub position: Vec3,
  /// Facing as the spawn's angles in radians (`o_Angle`), heading in `y`.
  pub direction: Vec3,
  /// Level of the graph; `None` off it.
  pub level: Option<LevelId>,
  pub game_vertex: Option<GraphVertexId>,
}

impl ObjectPlace {
  /// Least length on the level of an object's unit facing by which its heading is told from its roll.
  const LEAST_LEVEL: f32 = 1e-4;

  /// Returns the level facing along engine-space `travel`, using the forward axis of `Fmatrix::setHPB`.
  ///
  /// A vertical or zero `travel` faces `+z`. The angle is computed in software (`libm`), so every platform gets the
  /// same bits.
  pub fn get_facing(travel: Vec3) -> Vec3 {
    Vec3::new(0.0, libm::atan2f(-travel.x, travel.z), 0.0)
  }

  /// Returns the facing along engine-space `travel` with its pitch, as [`Self::get_facing`] gives the heading.
  pub fn get_pitched_facing(travel: Vec3) -> Vec3 {
    Self::get_facing(travel).with_x(libm::atan2f(travel.y, libm::hypotf(travel.x, travel.z)))
  }

  /// Returns the unit vector that `direction`, an object's angles, faces: the inverse of [`Self::get_pitched_facing`].
  pub fn get_forward(direction: Vec3) -> Vec3 {
    let level: f32 = libm::cosf(direction.x);

    Vec3::new(
      -libm::sinf(direction.y) * level,
      libm::sinf(direction.x),
      libm::cosf(direction.y) * level,
    )
  }

  /// Returns the rotation of an object turned by `direction`, its angles (`Fmatrix::setHPB`).
  pub fn get_rotation(direction: Vec3) -> Quat {
    let [(sp, cp), (sh, ch), (sb, cb)]: [(f32, f32); 3] = direction.to_array().map(libm::sincosf);

    Quat::from_mat3(&Mat3::from_cols(
      Vec3::new(ch * cb - sp * sh * sb, -cp * sb, sp * ch * sb + sh * cb),
      Vec3::new(sp * sh * cb + ch * sb, cp * cb, sh * sb - sp * ch * cb),
      Vec3::new(-cp * sh, sp, cp * ch),
    ))
    .normalize()
  }

  /// Returns the angles of an object turned by `rotation`: the inverse of [`Self::get_rotation`]. One that faces
  /// straight up or down is given no roll.
  pub fn get_angles(rotation: Quat) -> Vec3 {
    let axes: Mat3 = Mat3::from_quat(rotation);
    let (side, up, forward): (Vec3, Vec3, Vec3) = (axes.x_axis, axes.y_axis, axes.z_axis);
    let level: f32 = libm::hypotf(forward.x, forward.z);
    let pitch: f32 = libm::atan2f(forward.y, level);

    if level < Self::LEAST_LEVEL {
      return Vec3::new(pitch, libm::atan2f(side.z, side.x), 0.0);
    }

    Vec3::new(pitch, libm::atan2f(-forward.x, forward.z), libm::atan2f(-side.y, up.y))
  }

  /// Returns whether `other` is bitwise the same place, as saves and the digest compare it.
  ///
  /// Unlike `==`, it tells signed zeros apart and holds a NaN equal to itself.
  pub fn is_same(&self, other: &Self) -> bool {
    let Self {
      position,
      direction,
      level,
      game_vertex,
    } = self;
    let bits = |vector: Vec3| vector.to_array().map(f32::to_bits);

    bits(*position) == bits(other.position)
      && bits(*direction) == bits(other.direction)
      && *level == other.level
      && *game_vertex == other.game_vertex
  }
}
