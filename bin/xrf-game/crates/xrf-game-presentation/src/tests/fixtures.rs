//! This crate's own test doubles; the helpers a dependent crate's tests share are in `crate::fixtures`.

use xrf_world::{WorldMusicCommand, WorldSceneSound};

use crate::sound::game_sound_view::GameSoundView;

/// View double that shows no level to hear and plays no music.
pub(crate) struct StubView;

impl GameSoundView for StubView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}
