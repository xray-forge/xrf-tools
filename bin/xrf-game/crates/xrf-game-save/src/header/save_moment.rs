use xrf_game_archive::Archived;

/// When a save was made, in the game and on the wall clock.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct SaveMoment {
  /// The loop's tick the snapshot was taken between.
  pub tick: u64,
  /// Game milliseconds since the game began.
  pub game_ms: u64,
  /// The game's time of day, in seconds since midnight.
  pub time_of_day_s: f32,
  /// When it was written, in milliseconds since the Unix epoch, which orders saves and finds the newest quick-save:
  /// quick-saves made within a second stay apart.
  pub written_unix_ms: u64,
}
