//! Walks the player until its stamina stops it: vitals' latches reach movement through the capabilities the act phase
//! hands it, with the limp beside them, and what movement says the body did is spent by vitals.

use xrf_game_contract::MovementAction;
use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_movement::{MovementEvent, MoverEvent, WalkPace};
use xrf_game_vitals::StaminaConfig;

use crate::fixtures::fixture_states::{STEP, player_id, press, static_data_mut, walking_state};
use crate::state::game_command::GameCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;

/// What a walk of the player did: its speed and stamina at the end, and every event of its ticks.
struct Walked {
  speed: f32,
  events: Vec<GameEvent>,
  stamina: f32,
}

/// Walks the player of the walking game `ticks` ticks at a time factor of 1 with `actions` held, its stamina at
/// `stamina` spent by `config`.
fn walk(config: StaminaConfig, stamina: f32, actions: &[MovementAction], ticks: usize) -> Walked {
  let mut game: GameState = walking_state();

  static_data_mut(&mut game).stamina = config;
  game.progress.time = GameTime::new(GameClock {
    factor: 1.0,
    ..GameClock::default()
  });
  game
    .world
    .stores
    .stamina
    .get_mut(player_id(), 0)
    .expect("the player's stamina")
    .set_value(stamina, &config);

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let pressed: Vec<GameCommand> = actions.iter().map(|action| press(*action, true)).collect();
  let mut events: Vec<GameEvent> = stepper.step(pressed).expect("a step");

  for _ in 1..ticks {
    events.extend(stepper.step([]).expect("a step"));
  }

  let game: &GameState = stepper.get_state();

  Walked {
    speed: game
      .get_player_mover()
      .and_then(|mover| mover.get_footing())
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
  let speed_with = |stamina: f32, actions: &[MovementAction]| -> f32 { walk(free, stamina, actions, 200).speed };
  let sprint: [MovementAction; 2] = [MovementAction::Sprint, MovementAction::Forward];

  assert!((speed_with(1.0, &sprint) - 5.76).abs() < 0.05);
  // Limping under 0.18 neither runs nor sprints: a walk, its toggle kept.
  assert!((speed_with(0.15, &sprint) - 1.15).abs() < 0.02, "limping walks");
  // Under 0.0015 no key moves it.
  assert!(speed_with(0.001, &[MovementAction::Forward]) < 0.01, "exhausted stands");
  assert!(
    !walk(free, 0.05, &[MovementAction::Up], 200)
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
  let spent = |actions: &[MovementAction]| -> f32 { 1.0 - walk(spending, 1.0, actions, 300).stamina };
  let config: StaminaConfig = StaminaConfig::default();
  let ratio: f32 = spent(&sprint) / spent(&[MovementAction::Forward]);

  assert!(
    (ratio - config.sprint_factor / config.run_factor).abs() < 0.1,
    "sprint over run spends {ratio}"
  );
}

/// A limp begun walks on while the stamina stands between its thresholds, in the game that saved it and in one its save
/// opened, where a game not limping at that stamina runs.
#[test]
fn a_limp_begun_stops_a_run_between_the_thresholds_and_a_save_keeps_it() {
  let config: StaminaConfig = StaminaConfig {
    stand_power: 0.0,
    satiety_restore: 0.0,
    walk_power: 0.0,
    ..StaminaConfig::default()
  };
  let tired = || -> GameState {
    let mut game: GameState = walking_state();

    static_data_mut(&mut game).stamina = config;
    game
      .world
      .stores
      .stamina
      .get_mut(player_id(), 0)
      .expect("the player's stamina")
      .set_value(0.25, &config);

    game
  };
  let mut wounded: GameState = tired();

  wounded.world.stores.health.limping.insert(player_id(), (), 0);

  let mut loaded: GameState = tired();

  loaded.load_saved(wounded.take_saved()).expect("loaded");

  for (game, is_limping) in [(tired(), false), (wounded, true), (loaded, true)] {
    let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

    stepper.step([press(MovementAction::Forward, true)]).expect("a step");

    for _ in 1..200 {
      stepper.step([]).expect("a step");
    }

    let game: &GameState = stepper.get_state();
    let pace: Option<WalkPace> = game
      .get_player_mover()
      .and_then(|mover| mover.get_footing())
      .map(|footing| footing.pace);
    let expected: WalkPace = if is_limping { WalkPace::Walk } else { WalkPace::Run };

    assert_eq!(pace, Some(expected));
    assert_eq!(game.get_frame().is_limping, is_limping);
  }
}
