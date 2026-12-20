use std::sync::Arc;

use xrf_streaming::LoadWorkers;

use crate::host::world_level_source::WorldLevelSource;
use crate::sound::emitters::sound_outlet::SoundOutlet;

/// Where a level's sound frames go, asked of its source the first time a viewport shows the level, so a level kept
/// resident with no viewer opens no audio scene and builds no acoustics.
pub(crate) enum LevelSoundOutlet {
  /// No viewport has shown the level yet: the workers the source's sound will read on once it does.
  Unopened(LoadWorkers),
  /// What the source opened; none for a source that is not heard.
  Opened(Option<SoundOutlet>),
}

impl LevelSoundOutlet {
  /// Opens the outlet from `source` unless it is already open.
  pub(crate) fn open(&mut self, source: &Arc<dyn WorldLevelSource>) {
    if let Self::Unopened(workers) = self {
      *self = Self::Opened(source.open_sound(workers).map(SoundOutlet::new));
    }
  }

  /// Whether the source opened a place for the sound to play.
  pub(crate) fn is_open(&self) -> bool {
    matches!(self, Self::Opened(Some(_)))
  }

  pub(crate) fn get_mut(&mut self) -> Option<&mut SoundOutlet> {
    match self {
      Self::Unopened(_) => None,
      Self::Opened(outlet) => outlet.as_mut(),
    }
  }
}
