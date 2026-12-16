use xrf_game_state::fixtures::fixture_states::time_of_day_ms;

use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;

#[test]
fn reads_a_time_of_day_as_hours_and_minutes_and_nothing_else() {
  assert_eq!(
    GameTimeOfDayCommand::read_time_of_day("22:00"),
    Some(time_of_day_ms(22, 0))
  );
  assert_eq!(
    GameTimeOfDayCommand::read_time_of_day(" 9:05 "),
    Some(time_of_day_ms(9, 5))
  );
  assert_eq!(GameTimeOfDayCommand::read_time_of_day("00:00"), Some(0));
  assert_eq!(GameTimeOfDayCommand::read_time_of_day("24:00"), None);
  assert_eq!(GameTimeOfDayCommand::read_time_of_day("12:60"), None);
  assert_eq!(GameTimeOfDayCommand::read_time_of_day("12"), None);
  assert_eq!(GameTimeOfDayCommand::read_time_of_day("noon"), None);
}
