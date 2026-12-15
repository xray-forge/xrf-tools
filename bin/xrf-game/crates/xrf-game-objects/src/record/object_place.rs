use xrf_math::glam::Vec3;

/// Object place written by the registry (`ObjectRegistry::move_to`, `teleport_to`): engine-space position and facing,
/// graph level, and game and level vertices. The registry indexes objects by level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectPlace {
  pub position: Vec3,
  /// Facing as the record holds it: the spawn's angles in radians (`o_Angle`), heading in `y`.
  pub direction: Vec3,
  /// Graph level id; `None` off the graph.
  pub level: Option<u8>,
  pub game_vertex: Option<u16>,
  pub level_vertex: Option<u32>,
}

impl ObjectPlace {
  /// Returns the angles facing level along engine-space `travel`, whose forward axis `Fmatrix::setHPB` turns that way;
  /// a vertical or zero `travel` faces `+z`. Computed in software (`libm`), so it is the same on every platform.
  pub fn get_facing(travel: Vec3) -> Vec3 {
    Vec3::new(0.0, libm::atan2f(-travel.x, travel.z), 0.0)
  }

  /// Returns whether `other` is this place to the bit, as a save and the digest take it, where `==` holds a signed zero
  /// equal to the other and a NaN unequal to itself.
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
