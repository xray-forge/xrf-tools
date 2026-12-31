use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

/// Flight of a projectile that does not lie still after a tick, by which presentation shows its trail and draws it
/// leaving its launcher.
#[derive(Clone, Debug, PartialEq)]
pub struct GameFlight {
  pub id: ObjectId,
  pub entity: EntityName,
  /// Weapon that launched it; `None` for one thrown by hand.
  pub weapon: Option<ObjectId>,
  /// Tick at which it left.
  pub thrown: u64,
  /// Whether its engine burns.
  pub is_burning: bool,
  /// Metres a second in engine space.
  pub velocity: Vec3,
}
