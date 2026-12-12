//! Online objects as the world places them: frame contents drawn, revision moving only when what stands changes or a
//! static object moves, objects switched offline leaving, creatures created in play joining, held objects never
//! placed, and movable objects drawn between the two latest ticks.

use std::f32::consts::PI;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_combat::ViewState;
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopSession, LoopSnapshots, LoopState, LoopStepper};
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectVisual};
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::ClsId;
use xrf_world::{
  WorldHostObject, WorldHostTransform, WorldObjectFrame, WorldObjectKey, WorldObjectMobility, WorldObjectProvider,
  WorldObjectRead,
};

use crate::state::game_frame::GameFrame;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;
use crate::tests::fixtures;
use crate::visual::game_object_provider::GameObjectProvider;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Free-standing prop, neither released nor hidden until detected.
const PROP: RenderSpawnGroup = RenderSpawnGroup {
  category: RenderSpawnCategory::Props,
  is_released: false,
  is_detector_hidden: false,
};

/// Loop tick length, as the game runs it.
const TICK: Duration = Duration::from_millis(10);

/// Creates looks for slots 0 to 3, all static crates except slot 2, which draws nothing.
fn object_visuals() -> Arc<GameObjectVisuals> {
  object_visuals_of("crate", Some(PROP), WorldObjectMobility::Static)
}

/// Creates looks for slots 0 to 3, all creatures standing movable except slot 2, which draws nothing.
fn creature_visuals() -> Arc<GameObjectVisuals> {
  object_visuals_of("dog", None, WorldObjectMobility::Movable)
}

/// Creates looks for slots 0, 1 and 3 as `visual` in `group` with `mobility`.
fn object_visuals_of(
  visual: &str,
  group: Option<RenderSpawnGroup>,
  mobility: WorldObjectMobility,
) -> Arc<GameObjectVisuals> {
  let visual: Arc<str> = Arc::from(visual);

  Arc::new(GameObjectVisuals::new([0, 1, 3].map(|index| GameObjectVisual {
    id: ObjectId::of_index(index),
    visual: Arc::clone(&visual),
    pose: None,
    group,
    mobility,
  })))
}

/// Creates the online pose of slot `index` at `x` metres along, held by `holder` when given.
fn pose(index: u32, x: f32, holder: Option<u32>) -> GamePose {
  GamePose {
    id: ObjectId::of_index(index),
    position: Vec3::new(x, 0.0, 0.0),
    direction: Vec3::ZERO,
    holder: holder.map(ObjectId::of_index),
    teleports: 0,
    motion: None,
    visual: None,
    class: ClsId::OPhysS,
  }
}

/// Creates the frame of `tick` with `poses`.
fn frame(tick: u64, poses: Vec<GamePose>) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::default(),
      view: ViewState::default(),
      teleports: 0,
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      lean: 0.0,
      control: 0.0,
      gait: None,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
      poses,
      level_entered: 0,
      graph_level: None,
      player: ObjectId::of_index(99),
      active_item: None,
      weapon: None,
      condition: None,
      inventory: GameInventoryFrame::default(),
      searchable: Vec::new(),
      looked_at: None,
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
  assert_eq!(&*read.objects[1].visual, "crate");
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
  assert_eq!(&*after.objects[1].visual, "monsters\\dog\\dog_weak");
  assert_eq!(after.objects[1].pose.as_deref(), Some("stand_idle_0"));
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
  assert_eq!(&*lying.objects[0].visual, "dynamics\\weapons\\wpn_ak74\\wpn_ak74");
  assert_eq!(lying.objects[0].pose, None);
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
  let visual: Arc<str> = Arc::from("dog");
  let object_visuals: Arc<GameObjectVisuals> = Arc::new(GameObjectVisuals::new([GameObjectVisual {
    id: ObjectId::of_index(0),
    visual,
    pose: Some(Arc::from("stand_idle_0")),
    group: None,
    mobility: WorldObjectMobility::Movable,
  }]));
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals);
  let mut placed: GamePose = pose(0, 1.0, None);

  placed.position.z = 3.0;
  frames.publish(Instant::now(), frame(1, vec![placed]));

  let read: ProviderRead = read(&provider, None);
  let at: Vec3 = read.objects[0].transform.w_axis.truncate();

  // Engine `x` stays `x`, engine `z` turns to renderer `-z`; nothing sets a creature off its record's place.
  assert_eq!(at, Vec3::new(1.0, 0.0, -3.0));
  // The cycle its object visual idles it in goes to the world with its visual.
  assert_eq!(read.objects[0].pose.as_deref(), Some("stand_idle_0"));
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
  let mut state: GameState = fixtures::state();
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
fn frames_an_object_made_in_play_in_its_visual_and_a_spawn_placed_one_by_its_packet() {
  let mut state: GameState = fixtures::state();
  let rifle: ObjectVisual = ObjectVisual::of_name("dynamics\\weapons\\wpn_ak74\\wpn_ak74").expect("a visual");
  // A spawn-placed object that is no creature, wearing a visual its packet also draws it in.
  let placed: ObjectId = ObjectId::of_index(1);
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let made: ObjectId = objects
    .create(
      fixtures::record(
        String::from("wpn_ak74_made"),
        ClsId::WpAk74,
        Vec3::new(0.0, 0.0, 10.0),
        ObjectRecord::NO_SPAWN_ID,
      ),
      Some(fixtures::LEVEL),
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
  assert_eq!(framed(placed).visual, None, "its packet draws it");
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
  let creatures: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature_visuals());
  let props: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals());

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None), pose(1, 1.0, None)]));

  let creatures_revision: u64 = read(&creatures, None).get_revision();
  let props_revision: u64 = read(&props, None).get_revision();
  let turned: GamePose = GamePose {
    direction: Vec3::new(0.0, 1.0, 0.0),
    ..pose(1, 3.0, None)
  };

  frames.publish(Instant::now(), frame(2, vec![pose(0, 0.5, None), turned]));

  assert_eq!(
    read(&creatures, Some(creatures_revision)).answer,
    WorldObjectRead::Unchanged
  );
  assert_ne!(read(&props, Some(props_revision)).get_revision(), props_revision);
}

#[test]
fn changes_its_revision_with_what_stands_and_how() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let revision_of = |object_visuals: Arc<GameObjectVisuals>| -> u64 {
    read(&GameObjectProvider::new(Arc::clone(&frames), object_visuals), None).get_revision()
  };

  frames.publish(Instant::now(), frame(1, vec![pose(0, 0.0, None), pose(1, 1.0, None)]));

  let crates: u64 = revision_of(object_visuals());
  let released: RenderSpawnGroup = RenderSpawnGroup {
    is_released: true,
    ..PROP
  };

  assert_eq!(revision_of(object_visuals()), crates);

  // Another mobility, visual or group stands the objects again.
  for other in [
    object_visuals_of("crate", Some(PROP), WorldObjectMobility::Movable),
    object_visuals_of("barrel", Some(PROP), WorldObjectMobility::Static),
    object_visuals_of("crate", Some(released), WorldObjectMobility::Static),
  ] {
    assert_ne!(revision_of(other), crates);
  }

  // A movable object coming online and one going offline change what stands.
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature_visuals());
  let revision: u64 = read(&provider, None).get_revision();

  frames.publish(
    Instant::now(),
    frame(2, vec![pose(0, 0.0, None), pose(1, 1.0, None), pose(3, 3.0, None)]),
  );

  let appeared: u64 = read(&provider, Some(revision)).get_revision();

  assert_ne!(appeared, revision);

  frames.publish(Instant::now(), frame(3, vec![pose(1, 1.0, None), pose(3, 3.0, None)]));

  let left: u64 = read(&provider, Some(appeared)).get_revision();

  assert_ne!(left, appeared);
  assert_ne!(left, revision);
}

#[test]
fn draws_a_movable_object_between_the_two_latest_ticks_by_the_frames_factor() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature_visuals());
  let start: Instant = Instant::now();

  publish_two(&frames, start, vec![pose(0, 0.0, None)], vec![pose(0, 1.0, None)]);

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
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature_visuals());
  let start: Instant = Instant::now();
  let facing = |yaw: f32| GamePose {
    direction: Vec3::new(0.0, yaw, 0.0),
    ..pose(0, 0.0, None)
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
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), creature_visuals());
  let start: Instant = Instant::now();
  let placed: GamePose = GamePose {
    teleports: 1,
    ..pose(0, 50.0, None)
  };

  // Slot 0 placed far off, slot 1 gone offline, slot 3 new.
  publish_two(
    &frames,
    start,
    vec![pose(0, 0.0, None), pose(1, 1.0, None)],
    vec![placed, pose(3, 30.0, None)],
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

#[test]
fn reads_no_transform_of_a_held_static_or_unseen_object() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let look = |index: u32, mobility: WorldObjectMobility| GameObjectVisual {
    id: ObjectId::of_index(index),
    visual: Arc::from("dog"),
    pose: None,
    group: None,
    mobility,
  };
  let object_visuals: GameObjectVisuals = GameObjectVisuals::new([
    look(0, WorldObjectMobility::Movable),
    look(1, WorldObjectMobility::Movable),
    look(4, WorldObjectMobility::Static),
  ]);
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), Arc::new(object_visuals));
  let start: Instant = Instant::now();
  // Slot 1 is held by slot 0, slot 2 draws nothing and slot 4 is a static crate, all moving.
  let poses = |x: f32| {
    vec![
      pose(0, x, None),
      pose(1, x, Some(0)),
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
    LoopStepper::new(clock.get_step(), fixtures::state()),
    clock,
    LoopSession {
      paused_by: Some(GamePauseReason::DEVELOPER),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");
  let frames: &Arc<LoopSnapshots<GameFrame>> = game_loop.get_snapshots();
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(frames), creature_visuals());
  let start: Instant = Instant::now();

  assert!(frames.is_paused());

  // Two frames of the held loop's own, which steps no further while held.
  publish_two(frames, start, vec![pose(0, 0.0, None)], vec![pose(0, 1.0, None)]);

  let transforms: Vec<WorldHostTransform> = read_transforms(&provider, blended_at(start, 0.5));

  assert_eq!(transforms.len(), 1);
  assert!(get_position(&transforms[0].transform).abs_diff_eq(Vec3::new(1.0, 0.0, 0.0), 1e-6));
  assert!(!transforms[0].is_teleport);
}
