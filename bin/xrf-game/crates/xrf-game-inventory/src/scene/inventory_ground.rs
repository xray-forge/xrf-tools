use xrf_math::glam::Vec3;

/// Ground under a dropped item in an [`InventoryWorld`](crate::InventoryWorld).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InventoryGround {
  pub position: Vec3,
  /// Level vertex of the AI map. `None` where the map does not cover the ground.
  pub level_vertex: Option<u32>,
}
