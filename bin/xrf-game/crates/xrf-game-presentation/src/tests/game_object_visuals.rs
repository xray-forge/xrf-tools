//! Visuals of online objects: creatures, static objects, spawn marks and objects that are not drawn.

use std::sync::Arc;

use xray_spawn::{AlifeClass, ClsId};
use xrf_game_animation::CreatureKind;
use xrf_game_contract::CreatureType;
use xrf_game_objects::{ObjectId, ObjectTeleports};
use xrf_game_state::GamePose;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_world::WorldObjectMobility;

use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_spawn_mark::GameSpawnMark;

const DOG: &str = "monsters\\dog\\dog_red";

const NOVICE: &str = "actors\\stalker_neutral\\stalker_neutral_1";

const RIFLE: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

const CRATE: &str = "physics\\box\\box_wood_01";

const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

fn player() -> ObjectId {
  ObjectId::of_index(0)
}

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
    creature_type: match class {
      ClsId::SActor => Some(CreatureType::Actor),
      ClsId::AiStlS => Some(CreatureType::Stalker),
      ClsId::SmDogS => Some(CreatureType::Monster),
      ClsId::AiCrow => Some(CreatureType::Critter),
      _ => None,
    },
    class,
  }
}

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
  assert_eq!(drawn_dog.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  assert_eq!(
    drawn(&pose(ObjectId::of_index(5), Some(NOVICE), ClsId::AiStlS))
      .and_then(|drawn| drawn.pose)
      .as_deref(),
    Some(GameIdlePoses::STALKER)
  );
  // A crow is a creature without a kind, so it plays its visual's own idle.
  let crow: GameObjectVisual = drawn(&pose(
    ObjectId::of_index(6),
    Some("monsters\\crow\\crow"),
    ClsId::AiCrow,
  ))
  .expect("the crow is drawn");

  assert_eq!((crow.mobility, crow.pose), (WorldObjectMobility::Movable, None));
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
  // The level viewer does not draw restrictors.
  assert!(drawn(&pose(ObjectId::of_index(6), Some(DOG), ClsId::SpcRsS)).is_none());
  // A hanging lamp is drawn only when its placement says so.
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
  // The actor's body has a visual, but the view draws only its hands.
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
fn marks_a_spawn_object_only_where_its_group_is_not_its_classs() {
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

  // A crate in its class's group needs no mark; a released one does.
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
  // A hidden artefact, and a lamp spawned on R2, whose class has no group.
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
  // An object made in play takes the slot with a later generation, so the old mark does not apply.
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
