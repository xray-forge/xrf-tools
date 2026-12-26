use xrf_world::{WorldMusicCommand, WorldSceneSound};

/// Source of the shown level's sound report and control of its music: the drawn world, or a test double.
pub trait GameSoundView {
  /// Returns the shown level's scheduled sound with its audio scene, or `None` while the view shows no level.
  fn report_sound(&self) -> Option<WorldSceneSound>;

  /// Applies `command` to the level's music, returning false when no level shows or its sounds are not read yet.
  fn play_music(&self, command: &WorldMusicCommand) -> bool;
}
