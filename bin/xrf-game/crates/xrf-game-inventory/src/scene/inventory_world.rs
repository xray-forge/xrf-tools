use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::scene::inventory_ground::InventoryGround;

/// What the inventory reads of the world beyond the registry as an owner takes or drops an item: the owner's eye, which
/// bounds what it reaches and where ahead it drops, and the level's solid faces, which a dropped item lands on.
pub trait InventoryWorld {
  /// `owner`'s eye as its position and forward; `None` for an owner without one, which reaches anything it is told to
  /// take and drops at its feet.
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)>;

  /// Whether no solid face of the level stands between `from` and `to`.
  fn is_way_clear(&self, from: Vec3, to: Vec3) -> bool;

  /// The first solid face of the level under `point`; `None` over nothing.
  fn find_ground(&self, point: Vec3) -> Option<InventoryGround>;
}
