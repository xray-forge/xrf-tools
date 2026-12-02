use xrf_world::{WorldMusicCommand, WorldSceneSound};

/// Source of shown level sound reports and music control: the drawn world, or a test double.
pub(crate) trait GameSoundView {
  /// Returns what the shown level schedules with its audio scene; `None` while the view shows no level.
  fn report_sound(&self) -> Option<WorldSceneSound>;

  /// Applies `command` to the shown level music; returns false with no level shown or before its sounds are read.
  fn play_music(&self, command: &WorldMusicCommand) -> bool;
}
