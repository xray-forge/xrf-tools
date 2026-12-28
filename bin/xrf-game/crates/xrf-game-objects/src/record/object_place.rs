use xrf_game_graph::GraphVertexId;
use xrf_math::glam::Vec3;

/// Object place in engine space: position, facing, graph level, and game and level vertices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectPlace {
  pub position: Vec3,
  /// Facing as the spawn's angles in radians (`o_Angle`), heading in `y`.
  pub direction: Vec3,
  /// Graph level id; `None` off the graph.
  pub level: Option<u8>,
  pub game_vertex: Option<GraphVertexId>,
  pub level_vertex: Option<u32>,
}

impl ObjectPlace {
  /// Returns the level facing along engine-space `travel`, using the forward axis of `Fmatrix::setHPB`.
  ///
  /// A vertical or zero `travel` faces `+z`. The angle is computed in software (`libm`), so every platform gets the
  /// same bits.
  pub fn get_facing(travel: Vec3) -> Vec3 {
    Vec3::new(0.0, libm::atan2f(-travel.x, travel.z), 0.0)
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
      level_vertex,
    } = self;
    let bits = |vector: Vec3| vector.to_array().map(f32::to_bits);

    bits(*position) == bits(other.position)
      && bits(*direction) == bits(other.direction)
      && *level == other.level
      && *game_vertex == other.game_vertex
      && *level_vertex == other.level_vertex
  }
}
