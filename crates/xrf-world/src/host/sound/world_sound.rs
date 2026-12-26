use std::sync::Arc;

use crate::host::sound::world_sound_info::WorldSoundInfo;

/// Sound reference, relative to `sounds\` without an extension, with the info read from its file.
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
