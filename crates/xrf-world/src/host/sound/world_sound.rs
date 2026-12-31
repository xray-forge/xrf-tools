use std::sync::Arc;

use crate::host::sound::world_sound_info::WorldSoundInfo;

/// Sound reference, a path under `sounds` without the extension or the full path of a file, with the info read from the
/// file.
///
/// The info is `None` when the file is missing or cannot be loaded by the engine; such a sound plays nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldSound {
  pub reference: Arc<str>,
  pub info: Option<WorldSoundInfo>,
}

impl WorldSound {
  pub fn new(reference: &str, info: Option<WorldSoundInfo>) -> Self {
    Self {
      reference: Arc::from(reference),
      info,
    }
  }
}
