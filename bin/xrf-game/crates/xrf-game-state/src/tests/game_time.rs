use std::time::Duration;

use xrf_game_loop::{LoopState, LoopSystem, LoopTime};

use crate::fixtures::fixture_states::{STEP, time_of_day_ms, walking_state};
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::time::game_time_command::GameTimeCommand;
use crate::time::game_time_error::GameTimeError;

#[test]
fn runs_the_day_at_the_factor_set_from_then_on() {
  let mut time: GameTime = GameTime::new(GameClock::default());

  time.advance(Duration::from_secs(1));
  time
    .apply(GameTimeCommand::SetFactor { factor: 60.0 }, ())
    .expect("taken");
  time.advance(Duration::from_secs(1));

  // Ten game seconds before the change, sixty after.
  assert_eq!(time.get_elapsed(), 70_000);
  assert_eq!(time.get_clock().factor, 60.0);
}

#[test]
fn refuses_a_factor_that_is_no_number_above_zero_leaving_the_day_running() {
  let mut time: GameTime = GameTime::new(GameClock::default());

  for factor in [0.0, -6.0, f32::NAN, f32::INFINITY] {
    // Compared by its bits, because NaN does not equal itself.
    assert!(
      matches!(
        time.apply(GameTimeCommand::SetFactor { factor }, ()),
        Err(GameTimeError::Factor { factor: refused }) if refused.to_bits() == factor.to_bits()
      ),
      "{factor}"
    );
  }

  time.advance(Duration::from_secs(1));

  assert_eq!(time.get_clock().factor, GameClock::default().factor);
  assert_eq!(time.get_elapsed(), 10_000);
  assert_eq!(
    GameTimeError::Factor { factor: 0.0 }.to_string(),
    "a time factor of 0 is no number of game seconds a second above 0"
  );
}

#[test]
fn moves_forward_to_the_next_time_of_day_asked_and_never_back() {
  let mut time: GameTime = GameTime::new(GameClock::default());

  // 09:00 to 22:00 the same day.
  time
    .apply(
      GameTimeCommand::AdvanceTo {
        time_of_day: time_of_day_ms(22, 0),
      },
      (),
    )
    .expect("taken");

  assert_eq!(time.get_elapsed(), u64::from(time_of_day_ms(13, 0)));
  assert_eq!(GameClock::format_time_of_day(time.get_time_of_day()), "22:00");

  // 22:00 to 06:30 is the next morning, not back the same day.
  time
    .apply(
      GameTimeCommand::AdvanceTo {
        time_of_day: time_of_day_ms(6, 30),
      },
      (),
    )
    .expect("taken");

  assert_eq!(time.get_elapsed(), u64::from(time_of_day_ms(21, 30)));
  assert_eq!(GameClock::format_time_of_day(time.get_time_of_day()), "06:30");

  // The time it already is moves nothing.
  time
    .apply(
      GameTimeCommand::AdvanceTo {
        time_of_day: time_of_day_ms(6, 30),
      },
      (),
    )
    .expect("taken");

  assert_eq!(time.get_elapsed(), u64::from(time_of_day_ms(21, 30)));
}

#[test]
fn stamps_every_change_of_a_step_with_its_own_tick() {
  let mut game: GameState = walking_state();
  let time: LoopTime = LoopTime { tick: 0, step: STEP };

  for system in GameState::SYSTEMS {
    assert_eq!(game.progress.time.get_tick(), 0, "before {system:?}");
    game.step_system(*system, &time, &mut Vec::new()).expect("a step");
    game.apply_deferred();
  }

  assert_eq!(game.progress.time.get_tick(), 1);
  assert_eq!(game.progress.time.get_elapsed(), 100);
}

#[test]
fn shows_a_time_of_day_as_a_clock_does() {
  assert_eq!(GameClock::format_time_of_day(9.0 * 3_600.0 + 59.9), "09:00");
  assert_eq!(GameClock::format_time_of_day(GameClock::DAY + 61.0), "00:01");
}
