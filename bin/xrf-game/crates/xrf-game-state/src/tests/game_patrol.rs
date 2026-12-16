use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use uuid::Uuid;
use xrf_game_animation::{CreatureCycle, CreatureMotion};
use xrf_game_loop::{LoopCommandLog, LoopObserver, LoopState, LoopStepper};
use xrf_game_movement::MovementMode;
use xrf_game_navigation::{NavigationGrid, PatrolCommand, PatrolRouteType};
use xrf_game_objects::ObjectPlace;
use xrf_math::glam::{Vec3, Vec3Swizzles};

use crate::fixtures::fixture_recording::recorder;
use crate::fixtures::fixture_states::{
  PATROL, follow_patrol, load_next_level, navigation_grid, patrol_state, squad_id, squad_members, squad_state,
  walker_id,
};
use crate::record::game_recorded_command::GameRecordedCommand;
use crate::record::game_recorded_digest::GameRecordedDigest;
use crate::record::game_recorder::GameRecorder;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_recording_line::GameRecordingLine;
use crate::record::game_replay_check::GameReplayCheck;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Length of the recorded session in ticks.
const TICKS: u64 = 1_000;

/// Tick the walk starts at.
const FOLLOWED: u64 = 10;

/// Tick the walk stops at.
const STOPPED: u64 = 700;

/// Returns the session's commands at `tick`: the walker follows the patrol, then stops.
fn commands_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    FOLLOWED => vec![GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))],
    STOPPED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Stop {
      object: walker_id().get_raw(),
    }))],
    _ => Vec::new(),
  }
}

fn header() -> GameRecordingHeader {
  GameRecordingHeader {
    version: GameRecordingHeader::VERSION,
    spawn: String::from("all"),
    spawn_guid: Uuid::nil(),
    seed: 7,
    rules: GameRules::default(),
    mode: MovementMode::Fly,
    tick_rate: 100,
    fields: Vec::new(),
  }
}

/// Returns where the walker stands in `stepper`'s state.
fn walker_at(stepper: &LoopStepper<GameState>) -> Vec3 {
  stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(walker_id())
    .expect("the walker's record")
    .position
}

/// Returns the squad session's commands at `tick`: the squad follows the patrol, then stops.
fn squad_commands_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    FOLLOWED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
      object: squad_id().get_raw(),
      patrol: String::from(PATROL),
      route_type: PatrolRouteType::Continue,
    }))],
    STOPPED => vec![GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Stop {
      object: squad_id().get_raw(),
    }))],
    _ => Vec::new(),
  }
}

/// A session recorded to a file and the same game stepped again from the file's lines.
struct Replayed {
  recorded: LoopStepper<GameState>,
  replayed: LoopStepper<GameState>,
  /// Patrol commands the file holds, in order.
  patrols: Vec<PatrolCommand>,
}

/// Records [`TICKS`] ticks of the game `create` makes taking the commands of `commands_at`, showing `observe` each
/// step, then steps a new such game through the file's lines, checking it meets every digest.
fn record_and_replay(
  create: fn() -> GameState,
  commands_at: fn(u64) -> Vec<GameCommand>,
  mut observe: impl FnMut(u64, &LoopStepper<GameState>),
) -> Replayed {
  let file: PathBuf = std::env::temp_dir().join(format!(
    "xrf-game-patrol-{}-{:?}.jsonl",
    std::process::id(),
    std::thread::current().id()
  ));
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), create());

  {
    let mut recorder: GameRecorder = recorder(&file, &header());

    for tick in 0..TICKS {
      let commands: Vec<GameCommand> = commands_at(tick);

      recorder.on_commands(tick, &commands);
      stepper.step(commands).expect("a step");
      recorder.on_step(&stepper);
      observe(tick, &stepper);
    }
    // Dropped, the recorder writes where the session ended.
  }

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();
  let mut digests: BTreeMap<u64, GameRecordedDigest> = BTreeMap::new();
  let mut fields: Vec<String> = Vec::new();
  let mut patrols: Vec<PatrolCommand> = Vec::new();

  for line in std::fs::read_to_string(&file).expect("the recording reads").lines() {
    match serde_json::from_str::<GameRecordingLine>(line).expect("a recording's line") {
      GameRecordingLine::Header(read) => {
        fields.clone_from(&read.fields);
        assert_eq!(read, header().with_opened(fields.clone(), GameRules::default()));
      }
      GameRecordingLine::Command { tick, command } => {
        if let GameRecordedCommand::World(GameWorldCommand::Patrol(command)) = &command {
          patrols.push(command.clone());
        }

        log
          .push(tick, command.into_command(&mut load_next_level).expect("a command"))
          .expect("in order");
      }
      GameRecordingLine::Digest { tick, digest, fields } => {
        digests.insert(
          tick,
          GameRecordedDigest::read(digest, &fields).expect("the fields read"),
        );
      }
      GameRecordingLine::Load { tick, .. } => panic!("the patrol loads at tick {tick}, which it never does"),
      GameRecordingLine::End { tick } => log.end_at(tick),
    }
  }

  assert_eq!(digests.len() as u64, TICKS / GameStateDigest::INTERVAL);

  // Stepped again from the same game through the file's own lines, the state follows the recording digest for digest.
  let mut replayed: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), create());
  let mut check: GameReplayCheck = GameReplayCheck::new(digests.clone(), TICKS, fields);

  for tick in 0..log.get_end() {
    replayed.step(log.take_at(tick)).expect("a step");
    check.compare(replayed.get_time().tick, replayed.get_state());
  }

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), digests.len());
  std::fs::remove_file(&file).expect("the recording is removed");

  Replayed {
    recorded: stepper,
    replayed,
    patrols,
  }
}

#[test]
fn records_a_squads_follow_and_stop_and_replays_them_to_every_digest() {
  let start: Vec3 = walker_at(&LoopStepper::new(Duration::from_millis(10), squad_state()));
  let mut followers_walked: bool = false;
  let replayed: Replayed = record_and_replay(squad_state, squad_commands_at, |tick, stepper| {
    let state: &GameState = stepper.get_state();

    if tick == STOPPED - 1 {
      // Both followers hold their slots behind the walking commander, the squad's record on it.
      assert_eq!(
        state
          .world
          .stores
          .navigation
          .slots
          .iter()
          .map(|(id, slot)| (id, slot.index))
          .collect::<Vec<_>>(),
        [(squad_members()[1], 0), (squad_members()[2], 1)]
      );
      assert_eq!(
        state
          .world
          .objects
          .get_records()
          .get(squad_id())
          .map(|record| record.position),
        Some(walker_at(stepper))
      );
      // From 20 m and 40 m off, each ran more than 10 m nearer.
      followers_walked = squad_members()[1..].iter().zip([20.0, 40.0]).all(|(member, start)| {
        let at: Vec3 = state
          .world
          .objects
          .get_records()
          .get(*member)
          .expect("a member")
          .position;

        at.distance(walker_at(stepper)) < start - 10.0
      });
    }
  });

  assert!(followers_walked, "the followers came up behind their commander");
  assert!(walker_at(&replayed.recorded).distance(start) > 3.0);
  assert!(replayed.recorded.get_state().world.stores.navigation.slots.is_empty());
  assert!(
    replayed
      .recorded
      .get_state()
      .world
      .stores
      .navigation
      .requests
      .is_empty()
  );
  assert_eq!(
    replayed.patrols,
    [
      PatrolCommand::Follow {
        object: squad_id().get_raw(),
        patrol: String::from(PATROL),
        route_type: PatrolRouteType::Continue,
      },
      PatrolCommand::Stop {
        object: squad_id().get_raw()
      }
    ]
  );
  assert_eq!(walker_at(&replayed.replayed), walker_at(&replayed.recorded));
}

#[test]
fn records_a_follow_and_a_stop_and_replays_them_to_every_digest() {
  let start: Vec3 = walker_at(&LoopStepper::new(Duration::from_millis(10), patrol_state()));
  let mut stopped_at: Vec3 = start;
  let replayed: Replayed = record_and_replay(patrol_state, commands_at, |tick, stepper| {
    if tick == STOPPED {
      stopped_at = walker_at(stepper);
    }
  });
  let stepper: &LoopStepper<GameState> = &replayed.recorded;

  // The walker walked several metres while it followed, and stood where the stop found it.
  assert!(stopped_at.distance(start) > 3.0, "{start} to {stopped_at}");
  assert_eq!(walker_at(stepper), stopped_at);
  assert!(stepper.get_state().world.stores.navigation.routes.is_empty());
  assert_eq!(
    replayed.patrols,
    [
      follow_patrol(),
      PatrolCommand::Stop {
        object: walker_id().get_raw()
      }
    ]
  );
  assert_eq!(walker_at(&replayed.replayed), stopped_at);
}

#[test]
fn a_following_creature_plays_its_walk_from_the_tick_it_set_off() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), patrol_state());
  let motion_at = |stepper: &LoopStepper<GameState>| -> CreatureMotion {
    stepper
      .get_state()
      .get_frame()
      .poses
      .iter()
      .find(|pose| pose.id == walker_id())
      .and_then(|pose| pose.motion.clone())
      .expect("the walker's motion")
  };

  stepper.step([]).expect("a step");

  let standing: CreatureMotion = motion_at(&stepper);

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");

  for _ in 0..30 {
    stepper.step([]).expect("a step");
  }

  let walking: CreatureMotion = motion_at(&stepper);

  for _ in 0..30 {
    stepper.step([]).expect("a step");
  }

  assert_eq!((standing.cycle, standing.started), (CreatureCycle::Idle, 0));
  assert_eq!(walking.cycle, CreatureCycle::Walk);
  assert!(walking.started > standing.started);
  assert_eq!(motion_at(&stepper).started, walking.started, "the walk plays on");
}

#[test]
fn walks_a_creature_on_the_levels_ai_map_and_toward_its_points_on_a_level_without_one() {
  let walked = |navigation_grid: Option<NavigationGrid>| -> ObjectPlace {
    let mut state: GameState = patrol_state();

    state.level.navigation_grid = navigation_grid;

    let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

    stepper
      .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
      .expect("a step");

    for _ in 0..300 {
      stepper.step([]).expect("a step");
    }

    stepper
      .get_state()
      .world
      .objects
      .get_place(walker_id())
      .expect("the walker's place")
  };
  let on_map: ObjectPlace = walked(Some(navigation_grid(250)));
  let off_map: ObjectPlace = walked(None);

  // The same way across the ground, the map standing the walker on its plane and naming the node under it; without
  // one, at the patrol points' height on the points' own vertex.
  assert_eq!(on_map.position.xz(), off_map.position.xz());
  assert!(
    off_map.position.distance(Vec3::new(0.0, 0.0, 20.0)) > 1.0,
    "{}",
    off_map.position
  );
  assert!((on_map.position.y - 0.25).abs() < 1e-4, "{}", on_map.position);
  assert_eq!(off_map.position.y, 0.0);

  let column: u32 = (on_map.position.x + 5.0 + 0.5).floor() as u32;
  let row: u32 = (on_map.position.z - 15.0 + 0.5).floor() as u32;

  assert_eq!(on_map.level_vertex, Some(column * 16 + row));
  assert_eq!(off_map.level_vertex, Some(40));
}
