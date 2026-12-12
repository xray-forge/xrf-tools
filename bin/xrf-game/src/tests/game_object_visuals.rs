//! Object visuals of online objects: a creature created in play is drawn in the visual its pose wears, the one its
//! body is hit in, resting in its kind's idle; an item made in play stands static in its class's group; a spawned
//! creature dressed in another visual keeps its packet's object visual in it; held objects, the player and objects with
//! none are drawn as nothing; and one never passes to a later object in the same slot.

use std::borrow::Cow;
use std::sync::Arc;

use xrf_game_animation::CreatureKind;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::ClsId;
use xrf_world::WorldObjectMobility;

use crate::state::game_pose::GamePose;
use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The visual a dog's section names, as its record keeps it.
const DOG: &str = "monsters\\dog\\dog_red";

/// The visual a stalker's specific character names.
const NOVICE: &str = "actors\\stalker_neutral\\stalker_neutral_1";

/// The visual a spawned stalker's packet names.
const HERO: &str = "actors\\stalker_hero\\stalker_hero_1";

/// A free-standing prop's level viewer group.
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
    teleports: 0,
    motion: None,
    visual: visual.map(Arc::from),
    class,
  }
}

/// Creates the packet's object visual of a spawned stalker `id`, in `HERO`.
fn packet(id: ObjectId) -> GameObjectVisual {
  GameObjectVisual {
    id,
    visual: Arc::from(HERO),
    pose: Some(Arc::from(GameIdlePoses::STALKER)),
    group: Some(PROP),
    mobility: WorldObjectMobility::Movable,
  }
}

#[test]
fn draws_a_creature_created_in_play_in_the_visual_its_pose_wears() {
  let object_visuals: GameObjectVisuals = GameObjectVisuals::default();
  let dog: GamePose = pose(ObjectId::of_index(4), Some(DOG), ClsId::SmDogS);
  let drawn: Cow<'_, GameObjectVisual> = object_visuals.get_drawn(&dog, player()).expect("the dog is drawn");

  assert_eq!(&*drawn.visual, DOG);
  assert_eq!(drawn.id, dog.id);
  assert_eq!(drawn.group, None);
  assert_eq!(drawn.mobility, WorldObjectMobility::Movable);
  // A monster of any class rests in the stand idle every monster class plays.
  assert_eq!(drawn.pose.as_deref(), Some(GameIdlePoses::MONSTER));
  // A stalker rests standing unarmed.
  assert_eq!(
    object_visuals
      .get_drawn(&pose(ObjectId::of_index(5), Some(NOVICE), ClsId::AiStlS), player())
      .and_then(|drawn| drawn.pose.clone())
      .as_deref(),
    Some(GameIdlePoses::STALKER)
  );
  // One wearing nothing is drawn as nothing.
  assert!(
    object_visuals
      .get_drawn(&pose(ObjectId::of_index(6), None, ClsId::AiStlS), player())
      .is_none()
  );
}

#[test]
fn stands_an_item_made_in_play_static_in_its_classs_group() {
  let object_visuals: GameObjectVisuals = GameObjectVisuals::default();
  let rifle: GamePose = pose(
    ObjectId::of_index(4),
    Some("dynamics\\weapons\\wpn_ak74\\wpn_ak74"),
    ClsId::WpAk74,
  );
  let drawn: Cow<'_, GameObjectVisual> = object_visuals.get_drawn(&rifle, player()).expect("the rifle is drawn");

  assert_eq!(drawn.mobility, WorldObjectMobility::Static);
  assert_eq!(drawn.pose, None);
  assert_eq!(
    drawn.group,
    Some(RenderSpawnGroup {
      category: RenderSpawnCategory::Weapons,
      ..PROP
    })
  );
  assert_eq!(
    object_visuals
      .get_drawn(
        &pose(ObjectId::of_index(5), Some("equipments\\document"), ClsId::IIDoc),
        player()
      )
      .and_then(|drawn| drawn.group),
    Some(RenderSpawnGroup {
      category: RenderSpawnCategory::Items,
      ..PROP
    })
  );
  // A class the level viewer does not draw, as a restrictor, is drawn as nothing whatever it wears.
  assert!(
    object_visuals
      .get_drawn(&pose(ObjectId::of_index(6), Some(DOG), ClsId::SpcRsS), player())
      .is_none()
  );
}

#[test]
fn dresses_a_spawned_creature_in_its_poses_visual_over_its_packets_look() {
  let stalker: ObjectId = ObjectId::of_index(3);
  let object_visuals: GameObjectVisuals = GameObjectVisuals::new([packet(stalker)]);
  let dressed: Cow<'_, GameObjectVisual> = object_visuals
    .get_drawn(&pose(stalker, Some(NOVICE), ClsId::AiStlS), player())
    .expect("the stalker is drawn");

  assert_eq!(&*dressed.visual, NOVICE);
  assert_eq!(dressed.group, Some(PROP));
  assert_eq!(dressed.pose.as_deref(), Some(GameIdlePoses::STALKER));

  // Wearing its packet's visual, or none, it keeps the packet's object visual as it is.
  for worn in [Some(HERO), None] {
    assert!(matches!(
      object_visuals.get_drawn(&pose(stalker, worn, ClsId::AiStlS), player()),
      Some(Cow::Borrowed(drawn)) if *drawn == packet(stalker)
    ));
  }
}

#[test]
fn draws_nothing_a_holder_carries() {
  let object_visuals: GameObjectVisuals = GameObjectVisuals::new([packet(ObjectId::of_index(3))]);

  for id in [ObjectId::of_index(3), ObjectId::of_index(4)] {
    let held: GamePose = GamePose {
      holder: Some(ObjectId::of_index(0)),
      ..pose(id, Some(DOG), ClsId::SmDogS)
    };

    assert!(object_visuals.get_drawn(&held, player()).is_none());
  }
}

#[test]
fn draws_no_player_seen_in_first_person() {
  // The actor wears its visual in its record, which its body is hit in, but its hands stand for it in the view.
  let actor: GamePose = pose(player(), Some(HERO), ClsId::AiStlS);

  assert!(GameObjectVisuals::default().get_drawn(&actor, player()).is_none());
  assert!(
    GameObjectVisuals::new([packet(player())])
      .get_drawn(&actor, player())
      .is_none()
  );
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
fn gives_no_look_to_another_object_of_the_same_slot() {
  let first: ObjectId = ObjectId::new(5, 0).expect("an id");
  let next: ObjectId = ObjectId::new(5, 1).expect("an id");

  // A released spawned object's object visual: a created object taking its slot a generation on finds nothing.
  let released: GameObjectVisuals = GameObjectVisuals::new([packet(first)]);

  assert!(released.get(next).is_none());
  assert!(released.get_drawn(&pose(next, None, ClsId::AiStlS), player()).is_none());

  // The created object's own object visual: the released one's id finds nothing.
  let created: GameObjectVisuals = GameObjectVisuals::new([packet(next)]);

  assert!(created.get(next).is_some());
  assert!(created.get(first).is_none());
}
