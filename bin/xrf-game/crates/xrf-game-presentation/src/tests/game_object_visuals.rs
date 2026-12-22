//! Object visuals of online objects, one rule for every object: a creature is drawn movable in the visual its pose
//! wears, the one its body is hit in, resting in its kind's idle; anything else stands static in its class's group, or
//! its spawn mark's where the packet says more; held objects, the player, objects wearing none and classes the viewer
//! does not draw are drawn as nothing; and a mark never passes to a later object in the same slot.

use std::sync::Arc;

use xrf_game_animation::CreatureKind;
use xrf_game_objects::{ObjectId, ObjectTeleports};
use xrf_game_state::GamePose;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_world::WorldObjectMobility;

use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_spawn_mark::GameSpawnMark;

/// The visual a dog's section names, as its record keeps it.
const DOG: &str = "monsters\\dog\\dog_red";

/// The visual a stalker's specific character names.
const NOVICE: &str = "actors\\stalker_neutral\\stalker_neutral_1";

/// A rifle's visual.
const RIFLE: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

/// A crate's visual.
const CRATE: &str = "physics\\box\\box_wood_01";

/// A free-standing prop's plain level viewer group.
const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

/// The player, whose id each draw is given.
fn player() -> ObjectId {
  ObjectId::of_index(0)
}

/// Creates the online pose of `id` of `class`, wearing `visual` when given.
fn pose(id: ObjectId, visual: Option<&str>, class: ClsId) -> GamePose {
  GamePose {
    id,
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    holder: None,
    teleports: ObjectTeleports::default(),
    motion: None,
    bones: None,
    visual: visual.map(Arc::from),
    class,
  }
}

/// Draws `pose` with no spawn marks.
fn drawn(pose: &GamePose) -> Option<GameObjectVisual> {
  GameObjectVisuals::default().get_drawn(pose, player())
}

#[test]
fn draws_a_creature_movable_in_the_visual_its_pose_wears_resting_in_its_kinds_idle() {
  let dog: GamePose = pose(ObjectId::of_index(4), Some(DOG), ClsId::SmDogS);
  let drawn_dog: GameObjectVisual = drawn(&dog).expect("the dog is drawn");

  assert_eq!(&*drawn_dog.visual, DOG);
  assert_eq!(drawn_dog.id, dog.id);
  assert_eq!(drawn_dog.group, None);
  assert_eq!(drawn_dog.mobility, WorldObjectMobility::Movable);
  // A monster of any class rests in the stand idle every monster class plays.
  assert_eq!(drawn_dog.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  // A stalker rests standing unarmed.
  assert_eq!(
    drawn(&pose(ObjectId::of_index(5), Some(NOVICE), ClsId::AiStlS))
      .and_then(|drawn| drawn.pose)
      .as_deref(),
    Some(GameIdlePoses::STALKER)
  );
  // A crow is a creature with no kind: movable, in its visual's own idle.
  let crow: GameObjectVisual = drawn(&pose(
    ObjectId::of_index(6),
    Some("monsters\\crow\\crow"),
    ClsId::AiCrow,
  ))
  .expect("the crow is drawn");

  assert_eq!((crow.mobility, crow.pose), (WorldObjectMobility::Movable, None));
  // One wearing nothing is drawn as nothing.
  assert!(drawn(&pose(ObjectId::of_index(7), None, ClsId::AiStlS)).is_none());
}

#[test]
fn stands_anything_else_static_in_its_classs_group() {
  let rifle: GameObjectVisual = drawn(&pose(ObjectId::of_index(4), Some(RIFLE), ClsId::WpAk74)).expect("drawn");

  assert_eq!(rifle.mobility, WorldObjectMobility::Static);
  assert_eq!(rifle.pose, None);
  assert_eq!(
    rifle.group,
    Some(RenderSpawnGroup {
      category: RenderSpawnCategory::Weapons,
      ..PROP
    })
  );
  assert_eq!(
    drawn(&pose(ObjectId::of_index(5), Some(CRATE), ClsId::OPhysS)).and_then(|drawn| drawn.group),
    Some(PROP)
  );
  // A class the level viewer does not draw, as a restrictor, is drawn as nothing whatever it wears.
  assert!(drawn(&pose(ObjectId::of_index(6), Some(DOG), ClsId::SpcRsS)).is_none());
  // A hanging lamp stands only where its packet spawns it on R2, as its mark says.
  assert!(drawn(&pose(ObjectId::of_index(7), Some(CRATE), ClsId::SoHLamp)).is_none());
}

#[test]
fn stands_a_marked_spawn_object_in_its_marks_group() {
  let crate_id: ObjectId = ObjectId::of_index(3);
  let lamp_id: ObjectId = ObjectId::of_index(4);
  let released: RenderSpawnGroup = RenderSpawnGroup {
    is_released: true,
    ..PROP
  };
  let lamp: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Lamps,
    ..PROP
  };
  let object_visuals: GameObjectVisuals = GameObjectVisuals::new([
    GameSpawnMark {
      id: crate_id,
      group: released,
    },
    GameSpawnMark {
      id: lamp_id,
      group: lamp,
    },
  ]);

  assert_eq!(
    object_visuals
      .get_drawn(&pose(crate_id, Some(CRATE), ClsId::OPhysS), player())
      .and_then(|drawn| drawn.group),
    Some(released)
  );
  assert_eq!(
    object_visuals
      .get_drawn(&pose(lamp_id, Some(CRATE), ClsId::SoHLamp), player())
      .map(|drawn| (drawn.group, drawn.mobility)),
    Some((Some(lamp), WorldObjectMobility::Static))
  );
  assert_eq!(object_visuals.count_marks(), 2);
}

#[test]
fn draws_nothing_a_holder_carries() {
  for (id, class) in [
    (ObjectId::of_index(3), ClsId::WpAk74),
    (ObjectId::of_index(4), ClsId::SmDogS),
  ] {
    let held: GamePose = GamePose {
      holder: Some(ObjectId::of_index(0)),
      ..pose(id, Some(RIFLE), class)
    };

    assert!(drawn(&held).is_none());
  }
}

#[test]
fn draws_no_player_seen_in_first_person() {
  // The actor wears its visual in its record, which its body is hit in, but its hands stand for it in the view.
  assert!(drawn(&pose(player(), Some(NOVICE), ClsId::SActor)).is_none());
}

#[test]
fn rests_each_kind_of_creature_in_its_cycle_one_shared_cycle_a_kind() {
  let poses: GameIdlePoses = GameIdlePoses::default();

  assert_eq!(&*poses.get(CreatureKind::Stalker), "norm_torso_0_idle_0");
  assert_eq!(&*poses.get(CreatureKind::Monster), "stand_idle_0");
  assert!(Arc::ptr_eq(
    &poses.get(CreatureKind::Monster),
    &poses.get(CreatureKind::Monster)
  ));
}

#[test]
fn marks_a_spawn_object_only_where_its_packets_group_is_not_its_classs() {
  let id: ObjectId = ObjectId::of_index(3);
  let physic: AlifeClass = AlifeClass::from_cls_id(&ClsId::OPhysS);
  let lamp: AlifeClass = AlifeClass::from_cls_id(&ClsId::SoHLamp);
  let artefact: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Items,
    is_released: false,
    is_detector_hidden: true,
  };
  let on_r2: RenderSpawnGroup = RenderSpawnGroup {
    category: RenderSpawnCategory::Lamps,
    ..PROP
  };

  // A crate as its class stands it needs none; released, it does.
  assert_eq!(GameSpawnMark::of_group(id, PROP, &physic), None);
  assert!(
    GameSpawnMark::of_group(
      id,
      RenderSpawnGroup {
        is_released: true,
        ..PROP
      },
      &physic
    )
    .is_some()
  );
  // An artefact hidden until detected, and a lamp, whose class stands it nowhere, spawned on R2.
  assert!(GameSpawnMark::of_group(id, artefact, &AlifeClass::from_cls_id(&ClsId::Artefact)).is_some());
  assert_eq!(
    GameSpawnMark::of_group(id, on_r2, &lamp),
    Some(GameSpawnMark { id, group: on_r2 })
  );
}

#[test]
fn gives_no_mark_to_another_object_of_the_same_slot() {
  let first: ObjectId = ObjectId::new(5, 0).expect("an id");
  let next: ObjectId = ObjectId::new(5, 1).expect("an id");
  let released: RenderSpawnGroup = RenderSpawnGroup {
    is_released: true,
    ..PROP
  };
  // A released spawned object's mark: an object made in play taking its slot a generation on stands by its class.
  let marks: GameObjectVisuals = GameObjectVisuals::new([GameSpawnMark {
    id: first,
    group: released,
  }]);

  assert!(marks.get_mark(next).is_none());
  assert_eq!(
    marks
      .get_drawn(&pose(next, Some(CRATE), ClsId::OPhysS), player())
      .and_then(|drawn| drawn.group),
    Some(PROP)
  );
}
