//! Visuals of online objects: creatures, static objects and objects that are not drawn.

use std::sync::Arc;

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

const DOG: &str = "monsters\\dog\\dog_red";

const NOVICE: &str = "actors\\stalker_neutral\\stalker_neutral_1";

const RIFLE: &str = "dynamics\\weapons\\wpn_ak74\\wpn_ak74";

const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

fn player() -> ObjectId {
  ObjectId::of_index(0)
}

fn pose(id: ObjectId, visual: Option<&str>, creature_type: Option<CreatureType>) -> GamePose {
  GamePose {
    id,
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    holder: None,
    teleports: ObjectTeleports::default(),
    motion: None,
    bones: None,
    visual: visual.map(Arc::from),
    appearance: None,
    light: None,
    creature_type,
    is_projectile: false,
  }
}

fn drawn(pose: &GamePose) -> Option<GameObjectVisual> {
  GameObjectVisuals::default().get_drawn(pose, player())
}

#[test]
fn draws_a_creature_movable_in_the_visual_its_pose_wears_resting_in_its_kinds_idle() {
  let dog: GamePose = pose(ObjectId::of_index(4), Some(DOG), Some(CreatureType::Monster));
  let drawn_dog: GameObjectVisual = drawn(&dog).expect("the dog is drawn");

  assert_eq!(&*drawn_dog.visual, DOG);
  assert_eq!(drawn_dog.id, dog.id);
  assert_eq!(drawn_dog.group, None);
  assert_eq!(drawn_dog.mobility, WorldObjectMobility::Movable);
  assert_eq!(drawn_dog.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  assert_eq!(
    drawn(&pose(ObjectId::of_index(5), Some(NOVICE), Some(CreatureType::Stalker)))
      .and_then(|drawn| drawn.pose)
      .as_deref(),
    Some(GameIdlePoses::STALKER)
  );
  // A crow is a creature without a kind, so it plays its visual's own idle.
  let crow: GameObjectVisual = drawn(&pose(
    ObjectId::of_index(6),
    Some("monsters\\crow\\crow"),
    Some(CreatureType::Critter),
  ))
  .expect("the crow is drawn");

  assert_eq!((crow.mobility, crow.pose), (WorldObjectMobility::Movable, None));
  assert!(drawn(&pose(ObjectId::of_index(7), None, Some(CreatureType::Stalker))).is_none());
}

#[test]
fn stands_anything_else_static_in_the_games_one_group() {
  let rifle: GameObjectVisual = drawn(&pose(ObjectId::of_index(4), Some(RIFLE), None)).expect("drawn");

  assert_eq!(rifle.mobility, WorldObjectMobility::Static);
  assert_eq!(rifle.pose, None);
  assert_eq!(rifle.group, Some(PROP));
  assert!(
    drawn(&pose(ObjectId::of_index(5), None, None)).is_none(),
    "a place has no visual"
  );
}

#[test]
fn draws_nothing_a_holder_carries() {
  for (id, creature_type) in [
    (ObjectId::of_index(3), None),
    (ObjectId::of_index(4), Some(CreatureType::Monster)),
  ] {
    let held: GamePose = GamePose {
      holder: Some(ObjectId::of_index(0)),
      ..pose(id, Some(RIFLE), creature_type)
    };

    assert!(drawn(&held).is_none());
  }
}

#[test]
fn draws_no_player_seen_in_first_person() {
  // The actor's body has a visual, but the view draws only its hands.
  assert!(drawn(&pose(player(), Some(NOVICE), Some(CreatureType::Actor))).is_none());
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
fn draws_a_projectile_movable_in_its_items_visual() {
  let resting: GamePose = pose(ObjectId::of_index(3), Some("weapons\\f1"), None);
  let flying: GamePose = GamePose {
    is_projectile: true,
    ..resting.clone()
  };

  assert_eq!(drawn(&resting).expect("drawn").mobility, WorldObjectMobility::Static);
  assert_eq!(drawn(&flying).expect("drawn").mobility, WorldObjectMobility::Movable);
}
