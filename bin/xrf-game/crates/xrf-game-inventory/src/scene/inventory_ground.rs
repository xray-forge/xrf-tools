use xrf_math::glam::Vec3;

/// Where an item let go lies in an [`InventoryWorld`](crate::InventoryWorld).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InventoryGround {
  pub position: Vec3,
  /// Node of the AI map there; `None` where the map does not cover it.
  pub level_vertex: Option<u32>,
}
