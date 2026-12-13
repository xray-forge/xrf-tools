use xrf_math::glam::Vec3;

use crate::id::object_id::ObjectId;
use crate::record::object_place::ObjectPlace;
use crate::registry::object_registry::ObjectRegistry;
use crate::teleport::object_teleports::ObjectTeleports;
use crate::teleport::teleport_cause::TeleportCause;
use crate::teleport::teleport_kind::TeleportKind;
use crate::tests::fixtures::record;

const LEVEL: Option<u8> = Some(108);

fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

/// Returns object `index`'s place, every object standing at the origin, moved to `position`.
fn at(registry: &ObjectRegistry, index: u32, position: Vec3) -> ObjectPlace {
  ObjectPlace {
    position,
    ..registry.get_place(id(index)).expect("a place")
  }
}

fn teleports(count: u64, cuts: u64) -> ObjectTeleports {
  ObjectTeleports { count, cuts }
}

#[test]
fn counts_each_teleport_with_the_kind_its_cause_gives_across_the_distance_from_where_it_stood() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for index in 0..4 {
    assert!(registry.insert(id(index), record(), LEVEL));
  }

  let near: Vec3 = Vec3::new(0.0, 0.0, TeleportCause::SNAP_RANGE * 0.9);
  let far: Vec3 = near + Vec3::new(TeleportCause::SNAP_RANGE, 0.0, 0.0);

  assert!(registry.teleport_to(id(0), at(&registry, 0, near), TeleportCause::Pose));
  assert_eq!(
    registry.get_teleports(id(0)),
    teleports(1, 0),
    "a pose within the range snaps"
  );
  assert!(registry.teleport_to(id(0), at(&registry, 0, far), TeleportCause::Pose));
  assert_eq!(
    registry.get_teleports(id(0)),
    teleports(2, 1),
    "a pose its full range away cuts"
  );
  assert!(registry.teleport_to(id(0), at(&registry, 0, near), TeleportCause::Pose));
  assert_eq!(registry.get_teleports(id(0)), teleports(3, 2), "and so does one back");

  assert!(registry.teleport_to(id(1), at(&registry, 1, near), TeleportCause::Recovery));
  assert!(registry.teleport_to(
    id(1),
    at(&registry, 1, Vec3::new(0.0, -200.0, 0.0)),
    TeleportCause::Recovery
  ));
  assert_eq!(
    registry.get_teleports(id(1)),
    teleports(2, 1),
    "a recovery is told by its distance as a pose"
  );

  assert!(registry.teleport_to(id(2), at(&registry, 2, near), TeleportCause::Spawn));
  assert!(registry.teleport_to(id(2), at(&registry, 2, near), TeleportCause::LevelStart));
  assert_eq!(
    registry.get_teleports(id(2)),
    teleports(2, 2),
    "a spawn and a level start cut even on the spot"
  );

  assert!(registry.teleport_to(id(3), at(&registry, 3, Vec3::new(900.0, 0.0, 0.0)), TeleportCause::Drop));
  assert_eq!(
    registry.get_teleports(id(3)),
    teleports(1, 0),
    "a drop snaps from however far it was held"
  );

  assert!(!registry.teleport_to(id(7), at(&registry, 0, far), TeleportCause::Spawn));
  assert_eq!(
    registry.get_teleports(id(7)),
    ObjectTeleports::default(),
    "nothing counted for nothing"
  );
}

#[test]
fn counts_a_squad_with_the_kind_of_its_first_members_teleport() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for index in 0..3 {
    assert!(registry.insert(id(index), record(), LEVEL));
  }

  assert!(registry.join_group(id(0), id(1)));
  assert!(registry.join_group(id(0), id(2)));
  assert!(registry.teleport_to(id(1), at(&registry, 1, Vec3::X), TeleportCause::Pose));
  assert!(registry.teleport_to(id(1), at(&registry, 1, Vec3::new(60.0, 0.0, 0.0)), TeleportCause::Pose));

  assert_eq!(registry.get_teleports(id(1)), teleports(2, 1));
  assert_eq!(registry.get_teleports(id(0)), teleports(2, 1));
  assert_eq!(registry.get_teleports(id(2)), ObjectTeleports::default());

  assert!(registry.release(id(1)).contains(id(1)));

  assert_eq!(
    registry.get_teleports(id(1)),
    ObjectTeleports::default(),
    "a release forgets its cuts"
  );
}

#[test]
fn tells_the_strongest_teleport_between_two_readings_however_far_apart() {
  let before: ObjectTeleports = teleports(3, 1);

  assert_eq!(before.find_kind_since(&before), None);
  assert_eq!(teleports(5, 1).find_kind_since(&before), Some(TeleportKind::Snap));
  assert_eq!(teleports(5, 2).find_kind_since(&before), Some(TeleportKind::Cut));
  assert_eq!(
    teleports(2, 1).find_kind_since(&before),
    Some(TeleportKind::Snap),
    "a reading of a state loaded in place of a later one"
  );
  assert!(TeleportKind::Snap < TeleportKind::Cut, "a cut is the stronger");
}
