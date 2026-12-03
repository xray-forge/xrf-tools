use std::time::Duration;

use xrf_game_loop::{LoopOutcome, LoopSystem};

use crate::console::commands::game_time_commands::GameTimeCommands;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::time::game_time_command::GameTimeCommand;
use crate::time::game_time_error::GameTimeError;

/// Returns game milliseconds in `hours` hours and `minutes` minutes.
fn at(hours: u32, minutes: u32) -> u32 {
  (hours * 60 + minutes) * 60 * 1000
}

#[test]
fn runs_the_day_at_the_factor_set_from_then_on() {
  let mut time: GameTime = GameTime::new(GameClock::default());

  time.advance(Duration::from_secs(1));
  time.apply(GameTimeCommand::SetFactor { factor: 60.0 }, ());
  time.advance(Duration::from_secs(1));

  // Ten game seconds before the change, sixty after.
  assert_eq!(time.get_elapsed(), 70_000);
  assert_eq!(time.get_clock().factor, 60.0);
}

#[test]
fn refuses_a_factor_that_is_no_number_above_zero_leaving_the_day_running() {
  let mut time: GameTime = GameTime::new(GameClock::default());

  for factor in [0.0, -6.0, f32::NAN, f32::INFINITY] {
    // Compared by its bits, as a refused NaN is no number equal to itself.
    assert!(
      matches!(
        time.apply(GameTimeCommand::SetFactor { factor }, ()),
        LoopOutcome::Refused(GameTimeError::Factor { factor: refused }) if refused.to_bits() == factor.to_bits()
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
  time.apply(GameTimeCommand::AdvanceTo { time_of_day: at(22, 0) }, ());

  assert_eq!(time.get_elapsed(), u64::from(at(13, 0)));
  assert_eq!(GameClock::format_time_of_day(time.get_time_of_day()), "22:00");

  // 22:00 to 06:30 is the next morning, past midnight, not back the same day.
  time.apply(GameTimeCommand::AdvanceTo { time_of_day: at(6, 30) }, ());

  assert_eq!(time.get_elapsed(), u64::from(at(21, 30)));
  assert_eq!(GameClock::format_time_of_day(time.get_time_of_day()), "06:30");

  // The time it already is moves nothing.
  time.apply(GameTimeCommand::AdvanceTo { time_of_day: at(6, 30) }, ());

  assert_eq!(time.get_elapsed(), u64::from(at(21, 30)));
}

#[test]
fn reads_a_time_of_day_as_hours_and_minutes_and_nothing_else() {
  assert_eq!(GameTimeCommands::read_time_of_day("22:00"), Some(at(22, 0)));
  assert_eq!(GameTimeCommands::read_time_of_day(" 9:05 "), Some(at(9, 5)));
  assert_eq!(GameTimeCommands::read_time_of_day("00:00"), Some(0));
  assert_eq!(GameTimeCommands::read_time_of_day("24:00"), None);
  assert_eq!(GameTimeCommands::read_time_of_day("12:60"), None);
  assert_eq!(GameTimeCommands::read_time_of_day("12"), None);
  assert_eq!(GameTimeCommands::read_time_of_day("noon"), None);
}

#[test]
fn shows_a_time_of_day_as_a_clock_does() {
  assert_eq!(GameClock::format_time_of_day(9.0 * 3_600.0 + 59.9), "09:00");
  assert_eq!(GameClock::format_time_of_day(GameClock::DAY + 61.0), "00:01");
}
