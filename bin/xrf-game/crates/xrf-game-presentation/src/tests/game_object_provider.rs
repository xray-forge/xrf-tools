//! Objects as the provider gives them to the world: the drawn set, its revision, and interpolated movement.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_contract::{CreatureType, MovementInputState, ViewState};
use xrf_game_inventory::{AttachedModel, ItemAppearance};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopState, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, ObjectTeleports, ObjectVisual};
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameFrame, GamePauseReason, GamePose, GameState};
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::RenderSpawnCategory;
use xrf_visual::{BoneVisibility, LightKind, LightVolumetric, ObjectLight};
use xrf_world::{
  WorldHostObject, WorldHostObjectLight, WorldHostTransform, WorldObjectFrame, WorldObjectKey, WorldObjectMobility,
  WorldObjectProvider, WorldObjectRead,
};

use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;

const TICK: Duration = Duration::from_millis(10);

fn object_visuals() -> Arc<GameObjectVisuals> {
  Arc::default()
}

/// Slot 2 has no visual, so it is not drawn; every other slot is a crate.
fn pose(index: u32, x: f32, holder: Option<u32>) -> GamePose {
  GamePose {
    id: ObjectId::of_index(index),
    position: Vec3::new(x, 0.0, 0.0),
    direction: Vec3::ZERO,
    holder: holder.map(ObjectId::of_index),
    teleports: ObjectTeleports::default(),
    motion: None,
    bones: None,
    visual: (index != 2).then(|| Arc::from("crate")),
    appearance: None,
    light: None,
    creature_type: None,
    is_moving: false,
  }
}

fn dog(index: u32, x: f32) -> GamePose {
  GamePose {
    visual: Some(Arc::from("dog")),
    creature_type: Some(CreatureType::Monster),
    ..pose(index, x, None)
  }
}

fn frame(tick: u64, poses: Vec<GamePose>) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    restores: 0,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: ObjectTeleports::default(),
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      is_limping: false,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      elapsed_per_tick: 10,
      time_factor: 1.0,
      poses,
      flights: Vec::new(),
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      hand: None,
    },
  }
}

struct ProviderRead {
  answer: WorldObjectRead,
  objects: Vec<WorldHostObject>,
}

impl ProviderRead {
  fn get_revision(&self) -> u64 {
    let WorldObjectRead::Changed { revision } = self.answer else {
      panic!("a changed read, not {:?}", self.answer);
    };

    revision
  }

  fn list_keys(&self) -> Vec<WorldObjectKey> {
    self.objects.iter().map(|object| object.key).collect()
  }
}

fn read(provider: &GameObjectProvider, known: Option<u64>) -> ProviderRead {
  let mut frame: WorldObjectFrame = WorldObjectFrame::default();
  let answer: WorldObjectRead = provider.read(Instant::now(), known, &mut frame);

  ProviderRead {
    answer,
    objects: frame.objects,
  }
}

#[test]
fn waits_for_the_loops_first_frame() {
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::default(), object_visuals());

  assert_eq!(read(&provider, None).answer, WorldObjectRead::Waiting);
}

#[test]
fn feeds_each_online_object_with_a_look_and_no_holder_by_its_id() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  // Slot 2 has no visual, and slot 3 is held by slot 0.
  frames.publish(
    Instant::now(),
    frame(
      1,
      vec![
        pose(0, 0.0, None),
        pose(1, 1.0, None),
        pose(2, 2.0, None),
        pose(3, 0.0, Some(0)),
      ],
    ),
  );

  let read: ProviderRead = read(&provider, None);

  assert_eq!(read.list_keys(), [WorldObjectKey::new(0), WorldObjectKey::new(1)]);
  assert_eq!(read.objects[1].pick, 1);
  assert_eq!(read.objects[1].transform.w_axis.x, 1.0);
  assert_eq!(&*read.objects[1].model.visual, "crate");
}

fn lamp(index: u32, x: f32, holder: Option<u32>, light: &Arc<ObjectLight>) -> GamePose {
  GamePose {
    light: Some(Arc::clone(light)),
    ..pose(index, x, holder)
  }
}

#[test]
fn lists_the_light_of_each_object_with_a_visual_or_without_until_it_is_held() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let light: Arc<ObjectLight> = Arc::new(ObjectLight {
    kind: LightKind::Point,
    color: [1.0; 3],
    brightness: 1.0,
    range: 5.0,
    bone: String::new(),
    animation: String::new(),
    cone: 0.0,
    near: 0.1,
    projector: String::new(),
    is_shadowed: false,
    volumetric: LightVolumetric {
      is_asked: false,
      quality: 1.0,
      intensity: 1.0,
      distance: 1.0,
    },
    ambient: None,
  });
  let mut revisions: Vec<u64> = Vec::new();
  let mut tick: u64 = 0;
  let mut list = |poses: Vec<GamePose>| -> Vec<(u64, f32, bool)> {
    let mut read: WorldObjectFrame = WorldObjectFrame::default();

    tick += 1;
    frames.publish(Instant::now(), frame(tick, poses));

    let WorldObjectRead::Changed { revision } = provider.read(Instant::now(), None, &mut read) else {
      panic!("a first read changes");
    };

    revisions.push(revision);
    read
      .object_lights
      .iter()
      .map(|WorldHostObjectLight { key, light, transform }| (key.get_raw(), transform.w_axis.x, light.visual.is_some()))
      .collect()
  };

  // Slot 2 has no visual.
  assert_eq!(
    list(vec![
      pose(0, 0.0, None),
      lamp(1, 1.0, None, &light),
      lamp(2, 2.0, None, &light)
    ]),
    [(1, 1.0, true), (2, 2.0, false)]
  );
  assert_eq!(
    list(vec![
      pose(0, 0.0, None),
      lamp(1, 1.0, None, &light),
      lamp(2, 3.0, None, &light)
    ]),
    [(1, 1.0, true), (2, 3.0, false)]
  );
  assert_eq!(
    list(vec![
      pose(0, 0.0, None),
      lamp(1, 1.0, Some(0), &light),
      lamp(2, 3.0, None, &light)
    ]),
    [(2, 3.0, false)]
  );
  assert_eq!(list(vec![pose(0, 0.0, None), pose(2, 3.0, None)]), []);

  revisions.dedup();
  assert_eq!(revisions.len(), 4, "each change is a new revision");
}

#[test]
fn holds_its_revision_over_ticks_that_change_nothing_drawn() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None), pose(1, 1.0, None)]));

  let revision: u64 = read(&provider, None).get_revision();

  // A new tick and an undrawn object coming online keep the revision.
  frames.publish(
    Instant::now(),
    frame(2, vec![pose(0, 0.0, None), pose(1, 1.0, None), pose(2, 9.0, None)]),
  );

  let unchanged: ProviderRead = read(&provider, Some(revision));

  assert_eq!(unchanged.answer, WorldObjectRead::Unchanged);
  assert!(unchanged.objects.is_empty());

  frames.publish(
    Instant::now() + Duration::from_millis(10),
    frame(3, vec![pose(0, 0.0, None), pose(1, 4.0, None)]),
  );

  assert_ne!(read(&provider, Some(revision)).get_revision(), revision);
}

#[test]
fn reads_what_a_save_loaded_at_the_tick_drawn_last_draws() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None)]));

  let revision: u64 = read(&provider, None).get_revision();

  frames.publish(
    Instant::now(),
    LoopFrame {
      restores: 1,
      ..frame(1, vec![pose(1, 0.0, None)])
    },
  );

  assert_eq!(read(&provider, Some(revision)).list_keys(), [WorldObjectKey::new(1)]);
}

#[test]
fn leaves_out_an_object_switched_offline() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None), pose(1, 1.0, None)]));

  let revision: u64 = read(&provider, None).get_revision();

  frames.publish(Instant::now(), frame(2, vec![pose(1, 1.0, None)]));

  let after: ProviderRead = read(&provider, Some(revision));

  assert_ne!(after.get_revision(), revision);
  assert_eq!(after.list_keys(), [WorldObjectKey::new(1)]);
}

#[test]
fn draws_a_creature_created_in_play_in_the_visual_its_pose_wears() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None)]));

  let revision: u64 = read(&provider, None).get_revision();
  let created: GamePose = GamePose {
    visual: Some(Arc::from("monsters\\dog\\dog_weak")),
    creature_type: Some(CreatureType::Monster),
    ..pose(5, 2.0, None)
  };

  // The object was created after the game opened, so only the next frame names its visual.
  frames.publish(Instant::now(), frame(2, vec![pose(0, 0.0, None), created]));

  let after: ProviderRead = read(&provider, Some(revision));

  assert_ne!(after.get_revision(), revision);
  assert_eq!(after.list_keys(), [WorldObjectKey::new(0), WorldObjectKey::new(5)]);
  assert_eq!(&*after.objects[1].model.visual, "monsters\\dog\\dog_weak");
  assert_eq!(after.objects[1].model.pose.as_deref(), Some("stand_idle_0"));
  assert_eq!(after.objects[1].mobility, WorldObjectMobility::Movable);
}

#[test]
fn draws_an_item_made_in_play_static_where_it_lies_in_the_games_group() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let dropped: GamePose = GamePose {
    visual: Some(Arc::from("dynamics\\weapons\\wpn_ak74\\wpn_ak74")),
    ..pose(5, 2.0, None)
  };

  // No spawn packet names the dropped object, only the frame's pose.
  frames.publish(Instant::now(), frame(1, vec![dropped.clone()]));

  let lying: ProviderRead = read(&provider, None);

  assert_eq!(lying.list_keys(), [WorldObjectKey::new(5)]);
  assert_eq!(&*lying.objects[0].model.visual, "dynamics\\weapons\\wpn_ak74\\wpn_ak74");
  assert_eq!(lying.objects[0].model.pose, None);
  assert_eq!(lying.objects[0].mobility, WorldObjectMobility::Static);
  assert_eq!(
    lying.objects[0].group.map(|group| group.category),
    Some(RenderSpawnCategory::Props)
  );
  assert_eq!(lying.objects[0].transform.w_axis.truncate(), Vec3::new(2.0, 0.0, 0.0));

  frames.publish(
    Instant::now(),
    frame(
      2,
      vec![
        pose(0, 0.0, None),
        GamePose {
          holder: Some(ObjectId::of_index(0)),
          ..dropped
        },
      ],
    ),
  );

  assert_eq!(read(&provider, None).list_keys(), [WorldObjectKey::new(0)]);
}

#[test]
fn draws_an_object_where_its_pose_stands_with_its_looks_cycle() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let mut placed: GamePose = dog(0, 1.0);

  placed.position.z = 3.0;
  frames.publish(Instant::now(), frame(1, vec![placed]));

  let read: ProviderRead = read(&provider, None);
  let at: Vec3 = read.objects[0].transform.w_axis.truncate();

  // Engine `z` becomes renderer `-z`.
  assert_eq!(at, Vec3::new(1.0, 0.0, -3.0));
  assert_eq!(read.objects[0].model.pose.as_deref(), Some("stand_idle_0"));
  assert_eq!(
    frames.get_latest().expect("a frame").state.poses[0].position,
    Vec3::new(1.0, 0.0, 3.0)
  );
}

#[test]
fn draws_an_object_facing_where_its_place_was_turned_to_go() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let travels: [Vec3; 5] = [
    Vec3::Z,
    Vec3::X,
    Vec3::NEG_Z,
    Vec3::new(-3.0, 0.0, 4.0),
    Vec3::new(1.0, 2.0, -1.0),
  ];

  for (tick, travel) in (1..).zip(travels) {
    frames.publish(
      Instant::now(),
      frame(
        tick,
        vec![GamePose {
          direction: ObjectPlace::get_facing(travel),
          ..pose(0, 0.0, None)
        }],
      ),
    );

    let read: ProviderRead = read(&provider, None);
    let drawn: Vec3 = read.objects[0].transform.z_axis.truncate();
    // The axis is mirrored back into engine space, where the mirror flips both the axis and its `z`.
    let forward: Vec3 = Vec3::new(-drawn.x, -drawn.y, drawn.z);
    let level: Vec3 = Vec3::new(travel.x, 0.0, travel.z).normalize();

    // A climbing creature stays level.
    assert!(
      forward.abs_diff_eq(level, 1e-5),
      "facing {travel} drew forward {forward}"
    );
  }
}

#[test]
fn feeds_no_object_its_holder_carries() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(
    Instant::now(),
    frame(1, vec![pose(1, 1.0, None), pose(3, 1.0, Some(1))]),
  );

  assert_eq!(read(&provider, None).list_keys(), [WorldObjectKey::new(1)]);
}

#[test]
fn frames_each_online_object_with_what_holds_it() {
  let mut state: GameState = fixture_states::state();
  let holder: ObjectId = ObjectId::of_index(0);
  let held: ObjectId = ObjectId::of_index(1);

  assert!(state.world.objects.transfer(held, Some(holder), 0));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper.step([]).expect("a step");

  let poses: Vec<GamePose> = stepper.get_state().get_frame().poses;
  let holder_of = |id: ObjectId| poses.iter().find(|pose| pose.id == id).map(|pose| pose.holder);

  assert_eq!(holder_of(held), Some(Some(holder)));
  assert_eq!(holder_of(holder), Some(None));
}

#[test]
fn frames_every_online_object_in_the_visual_it_wears_spawn_placed_or_made_in_play() {
  let mut state: GameState = fixture_states::state();
  let rifle: ObjectVisual = ObjectVisual::of_name("dynamics\\weapons\\wpn_ak74\\wpn_ak74").expect("a visual");
  // A spawned object that is no creature but wears a rifle's visual, beside a rifle made in play.
  let placed: ObjectId = ObjectId::of_index(1);
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let made: ObjectId = objects
    .create(
      fixture_states::record(String::from("wpn_ak74_made"), "wpn_ak74", Vec3::new(0.0, 0.0, 10.0)),
      Some(*fixture_states::LEVEL),
    )
    .expect("an id");

  assert!(objects.get_creatures().get(placed).is_none());
  assert!(objects.set_visual(placed, rifle.clone()));
  assert!(objects.set_visual(made, rifle));
  objects.bring_online(made, 0);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper.step([]).expect("a step");

  let poses: Vec<GamePose> = stepper.get_state().get_frame().poses;
  let framed = |id: ObjectId| poses.iter().find(|pose| pose.id == id).expect("online");

  assert_eq!(
    framed(made).visual.as_deref(),
    Some("dynamics\\weapons\\wpn_ak74\\wpn_ak74")
  );
  assert_eq!(framed(placed).visual, framed(made).visual);
}

fn publish_two(frames: &LoopSnapshots<GameFrame>, start: Instant, previous: Vec<GamePose>, latest: Vec<GamePose>) {
  frames.publish(start, frame(1, previous));
  frames.publish(start + TICK, frame(2, latest));
}

fn read_transforms(provider: &GameObjectProvider, now: Instant) -> Vec<WorldHostTransform> {
  let mut frame: WorldObjectFrame = WorldObjectFrame::default();

  provider.read(now, None, &mut frame);

  frame.transforms
}

fn blended_at(start: Instant, alpha: f32) -> Instant {
  start + TICK + TICK.mul_f32(alpha)
}

fn get_position(transform: &Mat4) -> Vec3 {
  let at: Vec3 = transform.w_axis.truncate();

  Vec3::new(at.x, at.y, -at.z)
}

fn get_forward(transform: &Mat4) -> Vec3 {
  let drawn: Vec3 = transform.z_axis.truncate();

  Vec3::new(-drawn.x, -drawn.y, drawn.z)
}

#[test]
fn holds_its_revision_while_a_movable_object_moves_and_moves_it_when_a_static_one_does() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(
    Instant::now(),
    frame(1, vec![dog(0, 0.0), dog(1, 1.0), pose(3, 2.0, None)]),
  );

  let revision: u64 = read(&provider, None).get_revision();
  let turned: GamePose = GamePose {
    direction: Vec3::new(0.0, 1.0, 0.0),
    ..dog(1, 3.0)
  };

  frames.publish(
    Instant::now(),
    frame(2, vec![dog(0, 0.5), turned.clone(), pose(3, 2.0, None)]),
  );
  assert_eq!(read(&provider, Some(revision)).answer, WorldObjectRead::Unchanged);

  frames.publish(Instant::now(), frame(3, vec![dog(0, 0.5), turned, pose(3, 4.0, None)]));
  assert_ne!(read(&provider, Some(revision)).get_revision(), revision);
}

#[test]
fn changes_its_revision_with_what_stands_and_how() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let revision_of = |object_visuals: Arc<GameObjectVisuals>, poses: Vec<GamePose>| -> u64 {
    frames.publish(Instant::now(), frame(1, poses));

    read(&GameObjectProvider::new(Arc::clone(&frames), object_visuals), None).get_revision()
  };
  let crates = || vec![pose(0, 0.0, None), pose(1, 1.0, None)];
  let standing: u64 = revision_of(object_visuals(), crates());
  let barrel: GamePose = GamePose {
    visual: Some(Arc::from("barrel")),
    ..pose(1, 1.0, None)
  };

  assert_eq!(revision_of(object_visuals(), crates()), standing);

  assert_ne!(
    revision_of(object_visuals(), vec![pose(0, 0.0, None), dog(1, 1.0)]),
    standing
  );
  assert_ne!(
    revision_of(object_visuals(), vec![pose(0, 0.0, None), barrel]),
    standing
  );

  frames.publish(Instant::now(), frame(1, vec![dog(0, 0.0), dog(1, 1.0)]));

  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let revision: u64 = read(&provider, None).get_revision();

  frames.publish(Instant::now(), frame(2, vec![dog(0, 0.0), dog(1, 1.0), dog(3, 3.0)]));

  let appeared: u64 = read(&provider, Some(revision)).get_revision();

  assert_ne!(appeared, revision);

  frames.publish(Instant::now(), frame(3, vec![dog(1, 1.0), dog(3, 3.0)]));

  let left: u64 = read(&provider, Some(appeared)).get_revision();

  assert_ne!(left, appeared);
  assert_ne!(left, revision);
}

#[test]
fn draws_a_movable_object_between_the_two_latest_ticks_by_the_frames_factor() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let start: Instant = Instant::now();

  publish_two(&frames, start, vec![dog(0, 0.0)], vec![dog(0, 1.0)]);

  for (alpha, x) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
    let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, alpha));

    assert_eq!(transforms.len(), 1);
    assert_eq!(transforms[0].key, WorldObjectKey::new(0));
    assert!(!transforms[0].is_teleport);
    assert!(
      get_position(&transforms[0].transform).abs_diff_eq(Vec3::new(x, 0.0, 0.0), 1e-5),
      "at {alpha} drawn at {}",
      get_position(&transforms[0].transform)
    );
  }
}

#[test]
fn turns_a_movable_object_the_short_way_across_the_half_turn() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let start: Instant = Instant::now();
  let facing = |yaw: f32| GamePose {
    direction: Vec3::new(0.0, yaw, 0.0),
    ..dog(0, 0.0)
  };

  // The angles are a fifth of a radian apart across the half turn, so the long way round would face backwards halfway.
  publish_two(&frames, start, vec![facing(PI - 0.1)], vec![facing(0.1 - PI)]);

  let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, 0.5));
  let forward: Vec3 = get_forward(&transforms[0].transform);

  assert!(forward.abs_diff_eq(Vec3::NEG_Z, 1e-5), "faced {forward}");
}

#[test]
fn snaps_a_movable_object_placed_or_new_to_the_latest_tick_as_a_teleport() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let start: Instant = Instant::now();
  let placed: GamePose = GamePose {
    teleports: ObjectTeleports { count: 1, cuts: 1 },
    ..dog(0, 50.0)
  };

  // Slot 0 is placed far away, slot 1 is offline and slot 3 is new.
  publish_two(
    &frames,
    start,
    vec![dog(0, 0.0), dog(1, 1.0)],
    vec![placed, dog(3, 30.0)],
  );

  let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, 0.5));
  let expected: [(WorldObjectKey, Vec3); 2] = [
    (WorldObjectKey::new(0), Vec3::new(50.0, 0.0, 0.0)),
    (WorldObjectKey::new(3), Vec3::new(30.0, 0.0, 0.0)),
  ];

  assert_eq!(transforms.len(), expected.len());

  for (transform, (key, position)) in transforms.iter().zip(expected) {
    assert_eq!(transform.key, key);
    assert!(transform.is_teleport);
    assert!(get_position(&transform.transform).abs_diff_eq(position, 1e-5));
  }
}

/// The teleport falls on an undrawn tick, so the two frames read show only a normal step.
#[test]
fn snaps_an_object_teleported_or_loaded_since_the_frame_drawn_before_on_ticks_undrawn() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let start: Instant = Instant::now();
  let placed = |x: f32| -> GamePose {
    GamePose {
      teleports: ObjectTeleports { count: 1, cuts: 0 },
      ..dog(0, x)
    }
  };
  let at = |tick: u32| -> Instant { start + TICK * tick };
  let draw = |tick: u32| -> bool { read_transforms(&provider, at(tick) + TICK / 2)[0].is_teleport };

  frames.publish(at(1), frame(1, vec![dog(0, 0.0)]));
  frames.publish(at(2), frame(2, vec![dog(0, 0.1)]));
  assert!(!draw(2));

  frames.publish(at(3), frame(3, vec![placed(5.0)]));
  frames.publish(at(4), frame(4, vec![placed(5.1)]));
  assert!(draw(4), "teleported on tick 3, which no frame drew");
  assert!(!draw(4), "the same two ticks drawn again");

  frames.publish(
    at(5),
    LoopFrame {
      restores: 1,
      ..frame(5, vec![placed(5.2)])
    },
  );
  frames.publish(
    at(6),
    LoopFrame {
      restores: 1,
      ..frame(6, vec![placed(5.3)])
    },
  );
  assert!(draw(6), "loaded on tick 5, which no frame drew");
  assert!(!draw(6));
}

#[test]
fn reads_no_transform_of_a_held_static_or_unseen_object() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let start: Instant = Instant::now();
  // Slot 1 is a held dog, slot 2 is not drawn and slot 4 is a static crate; all move.
  let poses = |x: f32| {
    vec![
      dog(0, x),
      GamePose {
        holder: Some(ObjectId::of_index(0)),
        ..dog(1, x)
      },
      pose(2, x, None),
      pose(4, x, None),
    ]
  };

  publish_two(&frames, start, poses(0.0), poses(1.0));

  let keys: Vec<WorldObjectKey> = read_transforms(&provider, blended_at(start, 0.5))
    .iter()
    .map(|transform| transform.key)
    .collect();

  assert_eq!(keys, [WorldObjectKey::new(0)]);
}

#[test]
fn draws_movable_objects_at_the_latest_tick_while_the_loop_stands_still() {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game_loop: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), fixture_states::state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");
  let frames: &Arc<LoopSnapshots<GameFrame>> = game_loop.get_snapshots();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(frames), object_visuals());
  let start: Instant = Instant::now();

  assert!(frames.is_paused());

  publish_two(frames, start, vec![dog(0, 0.0)], vec![dog(0, 1.0)]);

  let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, 0.5));

  assert_eq!(transforms.len(), 1);
  assert!(get_position(&transforms[0].transform).abs_diff_eq(Vec3::new(1.0, 0.0, 0.0), 1e-6));
  assert!(!transforms[0].is_teleport);
}

fn level_frame(tick: u64, entered: u32, restores: u64) -> LoopFrame<GameFrame> {
  let framed: LoopFrame<GameFrame> = frame(tick, vec![pose(0, 0.0, None)]);

  LoopFrame {
    restores,
    state: GameFrame {
      level_entered: entered,
      ..framed.state
    },
    ..framed
  }
}

#[test]
fn answers_only_frames_of_its_own_level() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let left: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), level_frame(1, 0, 0));

  assert!(matches!(read(&left, None).answer, WorldObjectRead::Changed { .. }));

  let entered: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals()).following(&left);

  assert_eq!(read(&entered, None).answer, WorldObjectRead::Waiting, "the level left");

  frames.publish(Instant::now(), level_frame(2, 1, 0));

  assert_eq!(read(&left, None).answer, WorldObjectRead::Waiting, "the level entered");
  assert_eq!(read(&entered, None).list_keys(), [WorldObjectKey::new(0)]);
}

// A restored save has its own count of entered levels.
#[test]
fn takes_the_levels_entered_count_of_a_save_put_in_place() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), level_frame(1, 3, 0));
  drop(read(&provider, None));
  frames.publish(Instant::now(), level_frame(2, 1, 1));

  assert_eq!(read(&provider, None).list_keys(), [WorldObjectKey::new(0)]);
}

#[test]
fn a_gun_on_the_ground_hides_what_it_lacks_and_carries_the_models_at_its_sockets() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let gun = |attachments: Vec<AttachedModel>| GamePose {
    appearance: Some(Arc::new(ItemAppearance {
      hidden_nodes: vec![Arc::from("launcher")],
      attachments,
    })),
    ..pose(5, 0.0, None)
  };
  let [scope, light] = [(1, 5), (3, 1)].map(|(item, parent)| AttachedModel {
    item: ObjectId::of_index(item),
    parent: ObjectId::of_index(parent),
    socket: Arc::from("socket"),
    visual: Arc::from("part"),
    hidden_nodes: Vec::new(),
  });

  frames.publish(Instant::now(), frame(1, vec![gun(Vec::new())]));

  let bare: ProviderRead = read(&provider, None);

  assert_eq!(
    bare.objects[0].bone_visibility,
    [BoneVisibility {
      bone: Arc::from("launcher"),
      is_visible: false,
    }]
  );

  frames.publish(Instant::now(), frame(2, vec![gun(vec![scope, light])]));

  let fitted: ProviderRead = read(&provider, Some(bare.get_revision()));
  let parents: Vec<Option<WorldObjectKey>> = fitted
    .objects
    .iter()
    .map(|object| object.attachment.as_ref().map(|attachment| attachment.parent))
    .collect();

  assert_eq!(fitted.list_keys(), [1, 3, 5].map(WorldObjectKey::new), "in their order");
  assert_eq!(
    parents,
    [Some(WorldObjectKey::new(5)), Some(WorldObjectKey::new(1)), None]
  );
  assert!(
    fitted.objects.iter().all(|object| object.model.is_animated
      && object.mobility == WorldObjectMobility::Movable
      && object.group == fitted.objects[2].group),
    "each keeps the bones it hides and hangs things on"
  );
}
