use xrf_math::glam::{Quat, Vec3};

/// Where an obstacle's own space stands in the world: its origin and its unit rotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstaclePlace {
  pub position: Vec3,
  pub rotation: Quat,
}
