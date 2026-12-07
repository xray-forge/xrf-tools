use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// What the inventory reads of the world beyond the registry as an owner takes or drops an item: the owner's eye, which
/// bounds what it reaches and where ahead it drops, and the ground a dropped item lands on.
pub trait InventoryWorld {
  /// `owner`'s eye as its position and forward; `None` for an owner without one, which reaches anything it is told to
  /// take and drops at its feet.
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)>;

  /// The ground under `point` as its position and level vertex, searched from `near`; `None` off the ground's map.
  fn find_ground(&self, point: Vec3, near: Option<u32>) -> Option<(Vec3, u32)>;
}
