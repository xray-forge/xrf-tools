use xrf_world::WorldSceneSound;

/// Where the sound of the level shown is reported: the world the view draws, which a test stands in for.
pub(crate) trait GameSoundView {
  /// What the level shown schedules, with the scene the audio plays it as; none while the view shows no level.
  fn report_sound(&self) -> Option<WorldSceneSound>;
}
