use xrf_game_objects::Archived;

/// When a save was made, in the game and on the wall clock.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct SaveMoment {
  /// The loop's tick the snapshot was taken between.
  pub tick: u64,
  /// Game milliseconds since the game began.
  pub game_ms: u64,
  /// The game's time of day, in seconds since midnight.
  pub time_of_day_s: f32,
  /// When it was written, in seconds since the Unix epoch, which orders saves and finds the newest quick-save.
  pub written_unix_s: u64,
}
