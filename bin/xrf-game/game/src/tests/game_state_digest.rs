use std::time::Duration;

use xrf_game_alife::{AlifeContext, AlifeEvent, AlifeHooks};
use xrf_game_hooks::HookRegistry;
use xrf_game_loop::{LoopStepper, LoopSystem, LoopTime};
use xrf_game_movement::{MovementAction, MovementCommand, MovementInput, MovementInputKind};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsActorSettings;

use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, state};
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::time::game_time_command::GameTimeCommand;

/// The tests' game with its A-Life stepped once at `tick` over an empty registry: its first update, which weighs and
/// updates nothing, so it differs from another stepped so at another tick only in the ticks its reports carry.
fn stepped_alife_at(tick: u64) -> GameState {
  let mut game: GameState = state();
  let hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut events: Vec<AlifeEvent> = Vec::new();

  game
    .progress
    .alife
    .step(
      &LoopTime {
        tick,
        ..LoopTime::new(Duration::from_millis(10))
      },
      AlifeContext {
        objects: &mut objects,
        hooks: &hooks,
        level: Some(LEVEL),
        actor: Vec3::ZERO,
        events: &mut events,
      },
    )
    .expect("A-Life steps");

  game
}

/// The recording format and the digest of the flight below at its end, pinned together: a change to what the digest
/// reads or to how a step moves the state parts every recording made before it, so the format goes up with the value.
const PINNED: (u32, &str) = (6, "47eee9838754e03f");

/// How many ticks the pinned flight lasts: A-Life updates a few dozen times in it.
const FLIGHT_TICKS: u64 = 1_000;

/// The command of `action` pressed or let go, as the player's keys send it.
fn press(action: MovementAction, is_pressed: bool) -> GameCommand {
  GameCommand::Movement(MovementCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

/// The commands `tick` of the pinned flight takes: forward along the field from the start, faster and sideways for a
/// while, the day sped up, a climb and a slide back left. It never turns, so every rotation stays exact on any
/// machine's maths library, and never walks, as the physics engine is not promised to repeat across machines.
fn flight_at(tick: u64) -> Vec<GameCommand> {
  match tick {
    0 => vec![press(MovementAction::Forward, true)],
    200 => vec![press(MovementAction::Accel, true), press(MovementAction::Right, true)],
    350 => vec![press(MovementAction::Accel, false), press(MovementAction::Right, false)],
    400 => vec![GameCommand::Time(GameTimeCommand::SetFactor { factor: 60.0 })],
    500 => vec![press(MovementAction::Up, true)],
    550 => vec![press(MovementAction::Up, false)],
    700 => vec![press(MovementAction::Left, true)],
    800 => vec![press(MovementAction::Left, false)],
    _ => Vec::new(),
  }
}

/// The tests' new game in flight, its seed fixed, stepped through the flight with every system run: movement, the
/// physics world, the game's time and A-Life's switch and schedule. Nothing in it reads a clock, a thread, a path or
/// a hash map's order, so its digest is the same on every machine and run of a build whose steps are this one's.
#[test]
fn pins_the_digest_of_a_fixed_flight_to_the_recording_format() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

  stepper.step(flight_at(0)).expect("a step");

  let online: usize = stepper.get_state().progress.objects.get_online().len();

  for tick in 1..FLIGHT_TICKS {
    stepper.step(flight_at(tick)).expect("a step");
  }

  let game: &GameState = stepper.get_state();

  // The flight went far enough along the field to bring more of it online, and A-Life's schedule ran late in it.
  assert!(game.progress.objects.get_online().len() > online);
  assert!(game.progress.alife.get_last_schedule().tick > Some(FLIGHT_TICKS - 30));

  let digest: String = GameStateDigest::of(stepper.get_time().tick, game).to_string();

  assert_eq!(
    (GameRecordingHeader::VERSION, digest.as_str()),
    PINNED,
    "the state's digest changed, so recordings made before no longer match: bump `GameRecordingHeader::VERSION`, \
     record again the replays kept to check the game against, then set the new version and digest in `PINNED`"
  );
}

#[test]
fn comes_to_the_same_digest_on_two_runs_of_the_flight() {
  let flown = || -> GameStateDigest {
    let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state());

    for tick in 0..FLIGHT_TICKS {
      stepper.step(flight_at(tick)).expect("a step");
    }

    GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
  };

  assert_eq!(flown(), flown());
}

#[test]
fn tells_an_object_teleported_from_one_moved_to_the_same_place() {
  let moved = |write: fn(&mut ObjectRegistry, ObjectId, ObjectPlace) -> bool| -> GameStateDigest {
    let mut game: GameState = state();
    let objects: &mut ObjectRegistry = &mut game.progress.objects;
    let place: ObjectPlace = ObjectPlace {
      position: Vec3::new(3.0, 0.0, 40.0),
      ..objects.get_place(ObjectId::of_index(2)).expect("a place")
    };

    assert!(write(objects, ObjectId::of_index(2), place));

    GameStateDigest::of(0, &game)
  };

  assert_eq!(moved(ObjectRegistry::move_to), moved(ObjectRegistry::move_to));
  assert_ne!(
    moved(ObjectRegistry::teleport_to),
    moved(ObjectRegistry::move_to),
    "the count of teleports is state"
  );
}

/// The tests' new game changed by `change`, digested at tick 0.
fn changed(change: fn(&mut GameState)) -> GameStateDigest {
  let mut game: GameState = state();

  change(&mut game);

  GameStateDigest::of(0, &game)
}

/// Each part of the state the steps move, changed alone where a command or a write can, moves the digest; the clock's
/// start, which no command writes, through a game time begun at another.
#[test]
fn moves_with_each_part_of_the_state() {
  let GameState {
    progress: _,
    level: GameLevelState {
      physics: _,
      graph_level: _,
    },
    movement: _,
    hooks: _,
  } = state();
  let GameProgress {
    seed: _,
    time: _,
    objects: _,
    alife: _,
    player: _,
  } = state().progress;
  let GameClock {
    start_time: _,
    factor: _,
  } = GameClock::default();
  let base: GameStateDigest = changed(|_| {});
  let moves = |name: &str, change: fn(&mut GameState)| {
    assert_ne!(changed(change), base, "a change of {name} moves no digest");
  };

  moves("seed", |game| game.progress.seed += 1);
  moves("elapsed time", |game| {
    game.progress.time.advance(Duration::from_millis(10));
  });
  moves("time factor", |game| {
    game.progress.time.apply(GameTimeCommand::SetFactor { factor: 2.0 });
  });
  moves("clock's start", |game| {
    game.progress.time = GameTime::new(GameClock {
      start_time: 0.0,
      ..*game.progress.time.get_clock()
    });
  });
  moves("objects", |game| {
    game
      .progress
      .objects
      .set_name(ObjectId::of_index(0), String::from("renamed"));
  });
  moves("A-Life", |game| {
    let hooks: HookRegistry = AlifeHooks::of_defaults().expect("A-Life's hooks");

    game
      .progress
      .alife
      .step(
        &LoopTime::new(Duration::from_millis(10)),
        AlifeContext {
          objects: &mut ObjectRegistry::default(),
          hooks: &hooks,
          level: None,
          actor: Vec3::ZERO,
          events: &mut Vec::new(),
        },
      )
      .expect("A-Life steps");
  });
  moves("player", |game| game.progress.player = ObjectId::of_index(0));
  moves("graph level", |game| game.level.graph_level = None);
  moves("movement", |game| {
    game.movement.apply(MovementCommand::ToggleMode);
  });
}

/// The physics world is compared through the player it moves and the hooks hold functions: neither is digested.
#[test]
fn leaves_the_physics_world_and_the_hooks_out_of_the_digest() {
  let base: GameStateDigest = changed(|_| {});

  assert_eq!(
    changed(|game| {
      game
        .level
        .physics
        .create_actor(&PhysicsActorSettings::default(), Vec3::new(0.0, 50.0, 0.0))
        .expect("an actor");
    }),
    base
  );
  assert_eq!(changed(|game| game.hooks = HookRegistry::default()), base);
}

#[test]
fn leaves_the_ticks_of_alifes_last_sweep_and_schedule_out_of_the_digest() {
  let early: GameState = stepped_alife_at(0);
  let late: GameState = stepped_alife_at(7);

  assert_eq!(early.progress.alife.get_last_switch().tick, Some(0));
  assert_eq!(late.progress.alife.get_last_switch().tick, Some(7));
  assert_eq!(late.progress.alife.get_last_schedule().tick, Some(7));
  assert_ne!(early.progress.alife, late.progress.alife);
  assert_eq!(
    GameStateDigest::of(100, &early),
    GameStateDigest::of(100, &late),
    "the reports' ticks move no digest"
  );
}
