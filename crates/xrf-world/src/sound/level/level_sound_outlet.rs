use std::sync::Arc;

use xrf_streaming::LoadWorkers;

use crate::host::world_scene_source::WorldSceneSource;
use crate::sound::emitters::sound_outlet::SoundOutlet;

/// Outlet of a level's sound frames, opened from its source when a viewport first shows the level.
///
/// A level kept resident without a viewer therefore opens no audio scene and builds no acoustics.
pub(crate) enum LevelSoundOutlet {
  /// Not opened yet, with the workers on which the source's sound will read.
  Unopened(LoadWorkers),
  /// Opened by the source; `None` for a silent source.
  Opened(Option<SoundOutlet>),
}

impl LevelSoundOutlet {
  /// Opens the outlet from `source` unless it is already opened.
  pub(crate) fn open(&mut self, source: &Arc<dyn WorldSceneSource>) {
    if let Self::Unopened(workers) = self {
      *self = Self::Opened(source.open_sound(workers).map(SoundOutlet::new));
    }
  }

  /// Returns whether the source opened a sink.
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
