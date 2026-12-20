//! Online objects as the world places them: frame contents drawn in the visuals their poses wear, revision moving only
//! when what stands changes or a static object moves, objects switched offline leaving, objects made in play joining,
//! held objects never placed, and movable objects drawn between the two latest ticks.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_contract::{MovementInputState, ViewState};
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopState, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectTeleports, ObjectVisual};
use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameFrame, GamePauseReason, GamePose, GameState};
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::ClsId;
use xrf_world::{
  WorldHostObject, WorldHostTransform, WorldObjectFrame, WorldObjectKey, WorldObjectMobility, WorldObjectProvider,
  WorldObjectRead,
};

use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_spawn_mark::GameSpawnMark;

/// Free-standing prop, neither released nor hidden until detected.
const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// Creates object visuals with no spawn marks, every object standing by its class.
fn object_visuals() -> Arc<GameObjectVisuals> {
  Arc::default()
}

/// Creates the online pose of slot `index` at `x` metres along, held by `holder` when given: a crate, except slot 2,
/// which wears no visual and draws nothing.
fn pose(index: u32, x: f32, holder: Option<u32>) -> GamePose {
  GamePose {
    id: ObjectId::of_index(index),
    position: Vec3::new(x, 0.0, 0.0),
    direction: Vec3::ZERO,
    holder: holder.map(ObjectId::of_index),
    teleports: ObjectTeleports::default(),
    motion: None,
    visual: (index != 2).then(|| Arc::from("crate")),
    class: ClsId::OPhysS,
  }
}

/// Creates the online pose of a dog in slot `index` at `x` metres along, standing movable.
fn dog(index: u32, x: f32) -> GamePose {
  GamePose {
    visual: Some(Arc::from("dog")),
    class: ClsId::SmDogS,
    ..pose(index, x, None)
  }
}

/// Creates the frame of `tick` with `poses`.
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
      time_factor: 1.0,
      poses,
      level_entered: 0,
      is_level_simulated: true,
      graph_level: None,
      player: ObjectId::of_index(99),
      hand: None,
    },
  }
}

/// Answer of one provider read and the objects it appended.
struct ProviderRead {
  answer: WorldObjectRead,
  objects: Vec<WorldHostObject>,
}

impl ProviderRead {
  /// Returns the revision answered as changed.
  fn get_revision(&self) -> u64 {
    let WorldObjectRead::Changed { revision } = self.answer else {
      panic!("a changed read, not {:?}", self.answer);
    };

    revision
  }

  /// Returns the appended keys in order.
  fn list_keys(&self) -> Vec<WorldObjectKey> {
    self.objects.iter().map(|object| object.key).collect()
  }
}

/// Reads `provider` with the `known` revision.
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
fn waits_for_a_frame_a_life_updated_the_level_in() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let entering: LoopFrame<GameFrame> = frame(1, Vec::new());

  frames.publish(
    Instant::now(),
    LoopFrame {
      state: GameFrame {
        is_level_simulated: false,
        ..entering.state
      },
      ..entering
    },
  );
  assert_eq!(read(&provider, None).answer, WorldObjectRead::Waiting);

  frames.publish(Instant::now(), frame(2, vec![pose(0, 0.0, None)]));
  assert_eq!(read(&provider, None).list_keys(), [WorldObjectKey::new(0)]);
}

#[test]
fn feeds_each_online_object_with_a_look_and_no_holder_by_its_id() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  // Slot 2 has no object visual; slot 3 is held by slot 0.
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

#[test]
fn holds_its_revision_over_ticks_that_change_nothing_drawn() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None), pose(1, 1.0, None)]));

  let revision: u64 = read(&provider, None).get_revision();

  // A new tick, and an object drawn as nothing coming online, change nothing that stands.
  frames.publish(
    Instant::now(),
    frame(2, vec![pose(0, 0.0, None), pose(1, 1.0, None), pose(2, 9.0, None)]),
  );

  let unchanged: ProviderRead = read(&provider, Some(revision));

  assert_eq!(unchanged.answer, WorldObjectRead::Unchanged);
  assert!(unchanged.objects.is_empty());

  // One moving does.
  frames.publish(
    Instant::now() + Duration::from_millis(10),
    frame(3, vec![pose(0, 0.0, None), pose(1, 4.0, None)]),
  );

  assert_ne!(read(&provider, Some(revision)).get_revision(), revision);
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
    class: ClsId::SmDogS,
    ..pose(5, 2.0, None)
  };

  // A spawn command or A-Life made it after the game opened: the next tick's frame alone names its visual.
  frames.publish(Instant::now(), frame(2, vec![pose(0, 0.0, None), created]));

  let after: ProviderRead = read(&provider, Some(revision));

  assert_ne!(after.get_revision(), revision);
  assert_eq!(after.list_keys(), [WorldObjectKey::new(0), WorldObjectKey::new(5)]);
  assert_eq!(&*after.objects[1].model.visual, "monsters\\dog\\dog_weak");
  assert_eq!(after.objects[1].model.pose.as_deref(), Some("stand_idle_0"));
  assert_eq!(after.objects[1].mobility, WorldObjectMobility::Movable);
}

#[test]
fn draws_an_item_made_in_play_static_where_it_lies_in_its_classs_group() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());
  let dropped: GamePose = GamePose {
    visual: Some(Arc::from("dynamics\\weapons\\wpn_ak74\\wpn_ak74")),
    class: ClsId::WpAk74,
    ..pose(5, 2.0, None)
  };

  // Given in play and dropped: no packet names it, the frame's pose alone does.
  frames.publish(Instant::now(), frame(1, vec![dropped.clone()]));

  let lying: ProviderRead = read(&provider, None);

  assert_eq!(lying.list_keys(), [WorldObjectKey::new(5)]);
  assert_eq!(&*lying.objects[0].model.visual, "dynamics\\weapons\\wpn_ak74\\wpn_ak74");
  assert_eq!(lying.objects[0].model.pose, None);
  assert_eq!(lying.objects[0].mobility, WorldObjectMobility::Static);
  assert_eq!(
    lying.objects[0].group.map(|group| group.category),
    Some(RenderSpawnCategory::Weapons)
  );
  assert_eq!(lying.objects[0].transform.w_axis.truncate(), Vec3::new(2.0, 0.0, 0.0));

  // Taken up again, it is drawn as nothing.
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

  // Engine `x` stays `x`, engine `z` turns to renderer `-z`; nothing sets a creature off its record's place.
  assert_eq!(at, Vec3::new(1.0, 0.0, -3.0));
  // The cycle its kind idles in goes to the world with its visual.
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
    // The forward axis mirrored back through `z` into engine space, as the mirror flips the axis and its `z` both.
    let forward: Vec3 = Vec3::new(-drawn.x, -drawn.y, drawn.z);
    let level: Vec3 = Vec3::new(travel.x, 0.0, travel.z).normalize();

    // A climb faces level.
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
  // A spawn-placed object that is no creature, dressed as a rifle, beside a rifle made in play.
  let placed: ObjectId = ObjectId::of_index(1);
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let made: ObjectId = objects
    .create(
      fixture_states::record(
        String::from("wpn_ak74_made"),
        ClsId::WpAk74,
        Vec3::new(0.0, 0.0, 10.0),
        ObjectRecord::NO_SPAWN_ID,
      ),
      Some(fixture_states::LEVEL),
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
  assert_eq!(framed(made).class, ClsId::WpAk74);
  assert_eq!(framed(placed).visual, framed(made).visual);
}

/// Publishes `previous` at `start` and `latest` a tick later on `frames`.
fn publish_two(frames: &LoopSnapshots<GameFrame>, start: Instant, previous: Vec<GamePose>, latest: Vec<GamePose>) {
  frames.publish(start, frame(1, previous));
  frames.publish(start + TICK, frame(2, latest));
}

/// Reads the movable transforms of `provider` at `now`.
fn read_transforms(provider: &GameObjectProvider, now: Instant) -> Vec<WorldHostTransform> {
  let mut frame: WorldObjectFrame = WorldObjectFrame::default();

  provider.read(now, None, &mut frame);

  frame.transforms
}

/// Returns the instant `alpha` of the way from the latest of two frames published from `start` to the next tick.
fn blended_at(start: Instant, alpha: f32) -> Instant {
  start + TICK + TICK.mul_f32(alpha)
}

/// Returns where `transform` stands in engine space, its renderer `z` mirrored back.
fn get_position(transform: &Mat4) -> Vec3 {
  let at: Vec3 = transform.w_axis.truncate();

  Vec3::new(at.x, at.y, -at.z)
}

/// Returns the engine-space forward axis of `transform`, mirrored back through `z`.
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

  // Dogs walking and turning stand as they stood.
  frames.publish(
    Instant::now(),
    frame(2, vec![dog(0, 0.5), turned.clone(), pose(3, 2.0, None)]),
  );
  assert_eq!(read(&provider, Some(revision)).answer, WorldObjectRead::Unchanged);

  // A crate moving stands again.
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
  let released: Arc<GameObjectVisuals> = Arc::new(GameObjectVisuals::new([GameSpawnMark {
    id: ObjectId::of_index(1),
    group: RenderSpawnGroup {
      is_released: true,
      ..PROP
    },
  }]));
  let barrel: GamePose = GamePose {
    visual: Some(Arc::from("barrel")),
    ..pose(1, 1.0, None)
  };

  assert_eq!(revision_of(object_visuals(), crates()), standing);

  // Another mobility, visual or group stands the objects again.
  assert_ne!(
    revision_of(object_visuals(), vec![pose(0, 0.0, None), dog(1, 1.0)]),
    standing
  );
  assert_ne!(
    revision_of(object_visuals(), vec![pose(0, 0.0, None), barrel]),
    standing
  );
  assert_ne!(revision_of(released, crates()), standing);

  // A movable object coming online and one going offline change what stands.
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

  // A fifth of a radian apart across the half turn, where the long way round faces the other way halfway.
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

  // Slot 0 placed far off, slot 1 gone offline, slot 3 new.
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

/// A teleport made on a tick no frame drew, or a load, snaps the object there as a teleport on the next frame drawn,
/// though the two frames it reads moved it no further than a step; drawn again on the same two ticks, it moves on.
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
  // Slot 1 is a dog held by slot 0, slot 2 draws nothing and slot 4 is a static crate, all moving.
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

  // Two frames of the held loop's own, which steps no further while held.
  publish_two(frames, start, vec![dog(0, 0.0)], vec![dog(0, 1.0)]);

  let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, 0.5));

  assert_eq!(transforms.len(), 1);
  assert!(get_position(&transforms[0].transform).abs_diff_eq(Vec3::new(1.0, 0.0, 0.0), 1e-6));
  assert!(!transforms[0].is_teleport);
}

/// The test frame at `tick` on the level entered `entered`-th, after `restores` saves put in place, with one object.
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

// A provider answers the level its first frame stands on, and one made for the next level answers that one alone, so
// neither draws the other's objects while the view swaps them.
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

// A save goes in place on the level shown, counting its own levels entered, which binds the level anew.
#[test]
fn takes_the_levels_entered_count_of_a_save_put_in_place() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), level_frame(1, 3, 0));
  drop(read(&provider, None));
  frames.publish(Instant::now(), level_frame(2, 1, 1));

  assert_eq!(read(&provider, None).list_keys(), [WorldObjectKey::new(0)]);
}
