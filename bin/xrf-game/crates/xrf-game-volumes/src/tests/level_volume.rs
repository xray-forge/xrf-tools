//! Placing a volume where its object stands.

use xrf_game_objects::PlacementKey;
use xrf_math::glam::{Mat3, Vec3};

use crate::level::level_volume::LevelVolume;
use crate::part::volume_part::VolumePart;
use crate::part::volume_part_shape::VolumePartShape;

#[test]
fn stands_where_its_object_does_without_the_boxes_that_are_flat() {
  let ball: VolumePartShape = VolumePartShape::Sphere {
    center: Vec3::ZERO,
    radius: 5.0,
  };
  let flat: VolumePartShape = VolumePartShape::Box {
    center: Vec3::ZERO,
    sides: Mat3::from_diagonal(Vec3::new(1.0, 0.0, 1.0)),
  };
  let place = |shapes: Vec<VolumePartShape>| {
    let key: PlacementKey = PlacementKey::new(Some("shore"), "yard").expect("a key");

    LevelVolume::place(key, Vec3::X * 100.0, Vec3::ZERO, &VolumePart { shapes })
  };
  let yard: LevelVolume = place(vec![flat, ball]).expect("a volume");

  assert_eq!(yard.placement.as_str(), "shore.yard");
  assert_eq!(yard.shapes.len(), 1);
  assert!(yard.contains(Vec3::X * 104.0));
  assert!(!yard.contains(Vec3::ZERO));
  assert_eq!(place(vec![flat]), None);
}
