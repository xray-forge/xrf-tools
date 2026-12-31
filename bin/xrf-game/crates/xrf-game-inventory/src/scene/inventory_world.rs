use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// World queries that the inventory needs to take and drop items: the owner's eye, and what stands before it.
pub trait InventoryWorld {
  /// Returns the position and forward direction of the eye of `owner`, or `None` for an owner without one. Such an
  /// owner takes items at any distance and drops them over its feet.
  fn get_eye(&self, owner: ObjectId) -> Option<(Vec3, Vec3)>;

  /// Returns whether no solid face of the level is between `from` and `to`.
  fn is_way_clear(&self, from: Vec3, to: Vec3) -> bool;
}
