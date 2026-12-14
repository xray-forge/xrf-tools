//! The zones a level's spawn slows while the camera stands far, against `CCustomZone::net_Spawn`.

use std::f32::consts::FRAC_PI_2;

use xrf_collections::HashMap;
use xrf_level_source::fixtures::{new_abstract, new_artefact, new_object};
use xrf_level_source::{LevelSpawn, LevelSpawnRelease};
use xrf_math::glam::Vec3;
use xrf_math::{Sphere, Vector3d};
use xrf_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectCustomZone, AlifeObjectInherited, AlifeObjectMotion,
  AlifeObjectSpaceRestrictor, AlifeObjectTorridZone, ClsId, LastSpawnTime, Shape,
};
use xrf_world::WorldZone;

use crate::spawn::LevelSpawnZones;

/// A torrid zone spawned as object `id`, turned a quarter about the vertical, with one sphere a metre along its own
/// `+z` and `custom_data`.
fn new_torrid(id: u16, custom_data: &str) -> AlifeObject {
  let mut object: AlifeObject = new_object(
    "torrid",
    "fireball_zone",
    ClsId::ZTorrid,
    AlifeObjectInherited::CseAlifeTorridZone(Box::new(AlifeObjectTorridZone {
      base: AlifeObjectCustomZone {
        base: AlifeObjectSpaceRestrictor {
          base: AlifeObjectAbstract {
            custom_data: String::from(custom_data),
            ..new_abstract(AlifeObjectAbstract::INVALID_STORY_ID)
          },
          shape: vec![Shape::Sphere(Sphere {
            center: Vector3d::new(0.0, 0.0, 1.0),
            radius: 3.0,
          })],
          restrictor_type: 0,
        },
        max_power: 1.0,
        owner_id: u32::MAX,
        enabled_time: 0,
        disabled_time: 0,
        start_time_shift: 0,
      },
      motion: AlifeObjectMotion {
        motion_name: String::from("camera_effects\\fireball.anm"),
      },
      last_spawn_time: LastSpawnTime::Absent,
    })),
  );

  object.header.id = id;
  object.header.direction = Vector3d::new(0.0, FRAC_PI_2, 0.0);
  object
}

// Every zone slows but one its custom data keeps always fast, a released one, and what is no zone; the sphere stays in
// the zone's own space, which its spawn's turn carries into engine space.
#[test]
fn lists_the_kept_zones_that_slow_with_their_spheres() {
  let spawn: LevelSpawn = LevelSpawn {
    arrivals: Vec::new(),
    objects: vec![
      new_torrid(4, ""),
      new_torrid(5, "[fast_mode]\nalways_fast = true\n"),
      new_artefact("artefact", "af_medusa"),
      new_torrid(6, ""),
    ],
    releases: HashMap::from([(3, LevelSpawnRelease::RemoveObjects)]),
  };
  let zones: Vec<WorldZone> = LevelSpawnZones::list(&spawn);
  let [zone] = zones.as_slice() else {
    panic!("expected the one kept zone that slows, got {zones:?}")
  };

  assert_eq!(zone.id, 4);
  assert_eq!(zone.motion.as_deref(), Some("camera_effects\\fireball.anm"));
  assert_eq!((zone.center, zone.radius), (Vec3::new(0.0, 0.0, 1.0), 3.0));
  assert!(
    zone
      .transform
      .w_axis
      .truncate()
      .abs_diff_eq(Vec3::new(1.0, 2.0, 3.0), 1e-5)
  );

  // A metre along its own `+z`, turned a quarter, is a metre back along x from where it spawned.
  let sphere: Vec3 = zone.transform.transform_point3(zone.center);

  assert!(sphere.abs_diff_eq(Vec3::new(0.0, 2.0, 3.0), 1e-5), "{sphere}");
}
