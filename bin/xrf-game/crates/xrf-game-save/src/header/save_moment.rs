use xrf_game_serialization::StateSerialize;

/// Time of a save, in the game and on the wall clock.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct SaveMoment {
  /// Tick of the loop at the snapshot, which is taken between ticks.
  pub tick: u64,
  /// Game time since the game began, in milliseconds.
  pub game_ms: u64,
  /// Time of day in the game, in seconds since midnight.
  pub time_of_day_s: f32,
  /// Time of writing, in milliseconds since the Unix epoch. It orders saves, including quick-saves made within one
  /// second.
  pub written_unix_ms: u64,
}
