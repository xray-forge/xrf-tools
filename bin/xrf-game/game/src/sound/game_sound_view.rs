use xrf_world::{WorldMusicCommand, WorldSceneSound};

/// Where the sound of the level shown is reported and its music steered: the world the view draws, which a test stands
/// in for.
pub(crate) trait GameSoundView {
  /// What the level shown schedules, with the scene the audio plays it as; none while the view shows no level.
  fn report_sound(&self) -> Option<WorldSceneSound>;

  /// Does what `command` asks of the level shown's music, answering whether it could: not with no level shown, nor
  /// before its sounds are read.
  fn play_music(&self, command: &WorldMusicCommand) -> bool;
}
