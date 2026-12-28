//! Volumes placed from the spawn: which objects have one, on which level and where.

use xray_spawn::ClsId;
use xrf_collections::HashMap;
use xrf_game_graph::LevelId;
use xrf_game_objects::{ObjectRows, ObjectSwitching, Placement, PlacementKey, Placements};
use xrf_math::glam::{Mat3, Vec3};

use crate::level::spawn_volumes::SpawnVolumes;
use crate::part::volume_part::VolumePart;
use crate::part::volume_part_shape::VolumePartShape;

/// Creates the placement `name` at 100 m along x of `level`.
fn create_placement(name: &str, level: Option<LevelId>) -> Placement {
  Placement {
    key: PlacementKey::new(None, name).expect("a key"),
    level,
    story_id: None,
    holder: None,
    section: String::from("space_restrictor"),
    name: String::from(name),
    class: ClsId::SpcRsS,
    position: Vec3::new(100.0, 0.0, 0.0),
    direction: Vec3::ZERO,
    game_vertex: None,
    switching: ObjectSwitching::AlwaysOnline,
    custom_data: None,
    rows: ObjectRows::default(),
  }
}

#[test]
fn places_the_volumes_of_each_level_and_leaves_out_flat_boxes_and_objects_without_one() {
  let ball: VolumePartShape = VolumePartShape::Sphere {
    center: Vec3::ZERO,
    radius: 5.0,
  };
  let flat: VolumePartShape = VolumePartShape::Box {
    center: Vec3::ZERO,
    sides: Mat3::from_diagonal(Vec3::new(1.0, 0.0, 1.0)),
  };
  let shore: LevelId = LevelId::new(0, "shore");
  let mut placements: Placements = Placements::default();
  let mut parts: HashMap<PlacementKey, VolumePart> = HashMap::default();

  for (name, level, shapes) in [
    ("Zat_Yard", Some(shore), vec![flat, ball]),
    ("zat_flat", Some(shore), vec![flat]),
    ("zat_nowhere", None, vec![ball]),
    ("zat_door", Some(shore), Vec::new()),
  ] {
    let placement: Placement = create_placement(name, level);

    if !shapes.is_empty() {
      parts.insert(placement.key.clone(), VolumePart { shapes });
    }

    placements.add(placement).expect("a key of its own");
  }

  let volumes: SpawnVolumes = SpawnVolumes::of_placements(&placements, &parts);

  assert_eq!(volumes.get_names().iter().collect::<Vec<&String>>(), ["zat_yard"]);
  assert_eq!(volumes.get(Some(shore)).get_volumes().len(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::new(104.0, 0.0, 0.0)).count(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::ZERO).count(), 0);
  assert!(volumes.get(Some(LevelId::new(1, "hilltop"))).get_volumes().is_empty());
  assert!(volumes.get(None).get_volumes().is_empty());
}
