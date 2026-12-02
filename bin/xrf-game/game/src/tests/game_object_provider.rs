//! Online objects as the world places them: frame contents drawn, revision moving only on change, objects switched
//! offline leaving, and held objects never fed.

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{LoopFrame, LoopSnapshots, LoopSpans, LoopState, LoopTime};
use xrf_game_movement::{MovementCamera, MovementInputState, MovementMode, WalkStance};
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_world::{WorldHostObject, WorldObjectKey, WorldObjectProvider, WorldObjectRead};

use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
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

/// Creates looks for slots 0 to 3, all crates except slot 2, which draws nothing.
fn object_visuals() -> Arc<GameObjectVisuals> {
  let visual: Arc<str> = Arc::from("crate");

  Arc::new(GameObjectVisuals::new([0, 1, 3].map(|index| GameObjectVisual {
    id: ObjectId::of_index(index),
    visual: Arc::clone(&visual),
    pose: None,
    group: Some(PROP),
    offset: Vec3::ZERO,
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
  }
}

/// Creates the frame of `tick` with `poses`.
fn frame(tick: u64, poses: Vec<GamePose>) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::default(),
      teleports: 0,
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      gait: None,
      ground: None,
      time_of_day: 0.0,
      elapsed: 0,
      time_factor: 1.0,
      poses,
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
  let mut objects: Vec<WorldHostObject> = Vec::new();
  let answer: WorldObjectRead = provider.read(Instant::now(), known, &mut objects);

  ProviderRead { answer, objects }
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
fn draws_an_object_set_off_by_its_look_without_moving_its_pose() {
  let frames: Arc<LoopSnapshots<GameFrame>> = Arc::default();
  let visual: Arc<str> = Arc::from("dog");
  let object_visuals: Arc<GameObjectVisuals> = Arc::new(GameObjectVisuals::new([GameObjectVisual {
    id: ObjectId::of_index(0),
    visual,
    pose: Some(Arc::from("stand_idle_0")),
    group: None,
    offset: Vec3::new(2.0, 0.0, 3.0),
  }]));
  let provider: GameObjectProvider = GameObjectProvider::new(Arc::clone(&frames), object_visuals);

  frames.publish(Instant::now(), frame(1, vec![pose(0, 1.0, None)]));

  let read: ProviderRead = read(&provider, None);
  let at: Vec3 = read.objects[0].transform.w_axis.truncate();

  // Engine `x` stays `x`, engine `z` turns to renderer `-z`.
  assert_eq!(at, Vec3::new(3.0, 0.0, -3.0));
  // The cycle its object visual idles it in goes to the world with its visual.
  assert_eq!(read.objects[0].pose.as_deref(), Some("stand_idle_0"));
  assert_eq!(
    frames.get_latest().expect("a frame").state.poses[0].position,
    Vec3::new(1.0, 0.0, 0.0)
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

  assert!(state.progress.objects.set_parent(held, Some(holder)));

  state
    .step(
      &LoopTime {
        tick: 0,
        step: Duration::from_millis(10),
      },
      &mut Vec::<GameEvent>::new(),
      &mut LoopSpans::untimed(),
    )
    .expect("a step");

  let poses: Vec<GamePose> = state.get_frame().poses;
  let holder_of = |id: ObjectId| poses.iter().find(|pose| pose.id == id).map(|pose| pose.holder);

  assert_eq!(holder_of(held), Some(Some(holder)));
  assert_eq!(holder_of(holder), Some(None));
}
