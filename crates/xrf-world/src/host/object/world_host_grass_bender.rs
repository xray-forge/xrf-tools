use xrf_math::glam::Vec3;

/// Creature bending the grass around it this frame, in renderer space (`CMovementManager::update_path`,
/// `IGame_Persistent::GrassBendersUpdate`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostGrassBender {
  /// Key unique among the provider's benders, constant for one creature.
  pub key: u64,
  pub position: Vec3,
}
