use xrf_math::glam::Vec3;

/// A creature bending the grass about it this frame, as one moving updates its grass bender
/// (`CMovementManager::update_path`, `IGame_Persistent::GrassBendersUpdate`), in renderer space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostGrassBender {
  /// Unique among the provider's benders, and kept by one creature from frame to frame.
  pub key: u64,
  pub position: Vec3,
}
