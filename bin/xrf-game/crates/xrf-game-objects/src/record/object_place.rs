use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_math::glam::Vec3;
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
