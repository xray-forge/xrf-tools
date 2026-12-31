//! Stamina limits the player's movement, and movement spends stamina.

use xrf_game_contract::MovementAction;
use xrf_game_loop::LoopState;
use xrf_game_movement::{MovementEvent, MoverEvent, WalkPace};
use xrf_game_objects::ObjectCreature;
use xrf_game_vitals::StaminaConfig;

use crate::fixtures::fixture_states::{player_id, press, static_data_mut, walking_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;

/// Ticks a walk takes, twice those until the player's speed and pace no longer change.
const TICKS: usize = 40;

/// Speed and stamina at the end, and the events of all ticks.
struct Walked {
  speed: f32,
  events: Vec<GameEvent>,
  stamina: f32,
}

/// Creates the game of [`walking_state`] with a living player of `stamina`.
fn walking_with(config: StaminaConfig, stamina: f32) -> GameState {
  let mut game: GameState = walking_state();

  static_data_mut(&mut game).stamina = config;
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });
  game
    .world
    .stores
    .stamina
    .get_mut(player_id(), 0)
    .expect("the player's stamina")
    .set_value(stamina, &config);

  game
}

/// Uses a time factor of 1.
fn walk(config: StaminaConfig, stamina: f32, actions: &[MovementAction]) -> Walked {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = walking_with(config, stamina);

    game.progress.time = GameTime::new(GameClock {
      factor: 1.0,
      ..GameClock::default()
    });

    game
  });
  let pressed: Vec<GameCommand> = actions.iter().map(|action| press(*action, true)).collect();
  let mut events: Vec<GameEvent> = stepper.step(pressed);

  for _ in 1..TICKS {
    events.extend(stepper.step([]));
  }

  let game: &GameState = stepper.get_state();

  Walked {
    speed: game
      .get_player_body()
      .and_then(|body| body.get_footing())
      .map_or(0.0, |footing| footing.speed),
    events,
    stamina: game
      .world
      .stores
      .stamina
      .get(player_id())
      .expect("the player's stamina")
      .get_value(),
  }
}

#[test]
fn stamina_stops_a_sprint_a_run_a_jump_and_every_move_and_sprinting_spends_it() {
  let free: StaminaConfig = StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    walk_power: 0.0,
    jump_power: 0.0,
    ..StaminaConfig::default()
  };
  let speed_with = |stamina: f32, actions: &[MovementAction]| -> f32 { walk(free, stamina, actions).speed };
  let sprint: [MovementAction; 2] = [MovementAction::Sprint, MovementAction::Forward];

  assert!((speed_with(1.0, &sprint) - 5.76).abs() < 0.05);
  // Limping below 0.18 only walks, with the toggle kept.
  assert!((speed_with(0.15, &sprint) - 1.15).abs() < 0.02, "limping walks");
  // Below 0.0015 no key moves it.
  assert!(speed_with(0.001, &[MovementAction::Forward]) < 0.01, "exhausted stands");
  assert!(
    !walk(free, 0.05, &[MovementAction::Up])
      .events
      .iter()
      .any(|event| matches!(
        event,
        GameEvent::Movement(MoverEvent {
          event: MovementEvent::Jump(_),
          ..
        })
      )),
    "winded does not jump"
  );

  // Sprinting spends at sprint_k over a run's cost at accel_k.
  let spending: StaminaConfig = StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    ..StaminaConfig::default()
  };
  let spent = |actions: &[MovementAction]| -> f32 { 1.0 - walk(spending, 1.0, actions).stamina };
  let config: StaminaConfig = StaminaConfig::default();
  let ratio: f32 = spent(&sprint) / spent(&[MovementAction::Forward]);

  assert!(
    (ratio - config.sprint_factor / config.run_factor).abs() < 0.1,
    "sprint over run spends {ratio}"
  );
}

/// Between the thresholds, a player who was not limping still runs.
#[test]
fn a_limp_begun_stops_a_run_between_the_thresholds() {
  let config: StaminaConfig = StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    walk_power: 0.0,
    ..StaminaConfig::default()
  };

  for is_limping in [false, true] {
    let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
      let mut game: GameState = walking_with(config, 0.25);

      if is_limping {
        game.world.stores.health.limping.insert(player_id(), (), 0);
      }

      game
    });

    stepper.step([press(MovementAction::Forward, true)]);

    for _ in 1..TICKS {
      stepper.step([]);
    }

    let game: &GameState = stepper.get_state();
    let pace: Option<WalkPace> = game
      .get_player_body()
      .and_then(|body| body.get_footing())
      .map(|footing| footing.pace);
    let expected: WalkPace = if is_limping { WalkPace::Walk } else { WalkPace::Run };

    assert_eq!(pace, Some(expected));
    assert_eq!(game.get_frame().is_limping, is_limping);
  }
}
