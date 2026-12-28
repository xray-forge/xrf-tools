//! Finding the volumes at a point: across the grid's cells, and those too wide for it.

use xrf_game_objects::PlacementKey;
use xrf_math::glam::Vec3;

use crate::level::level_volume::LevelVolume;
use crate::level::level_volumes::LevelVolumes;
use crate::shape::volume_shape::VolumeShape;

fn create_ball(x: f32, radius: f32) -> VolumeShape {
  VolumeShape::Sphere {
    center: Vec3::new(x, 0.0, 0.0),
    radius,
  }
}

#[test]
fn finds_each_volume_once_wherever_its_shapes_reach() {
  let create = |shapes: Vec<VolumeShape>| LevelVolume {
    placement: PlacementKey::new(None, "zone").expect("a key"),
    shapes,
  };
  let volumes: LevelVolumes = LevelVolumes::new(vec![
    // Two balls that share a cell, over the border at 0.
    create(vec![create_ball(-2.0, 5.0), create_ball(2.0, 5.0)]),
    create(vec![create_ball(40.0, 3.0)]),
    // Too wide for the grid, with a small ball beside it.
    create(vec![create_ball(0.0, f32::MAX), create_ball(40.0, 1.0)]),
  ]);
  let list = |x: f32| -> Vec<usize> { volumes.list_at(Vec3::new(x, 0.0, 0.0)).collect() };

  assert_eq!(list(0.0), [0, 2]);
  assert_eq!(list(-6.9), [0, 2]);
  assert_eq!(list(40.0), [1, 2]);
  assert_eq!(list(5_000.0), [2]);
}
