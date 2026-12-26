use std::sync::Arc;

use crate::decode::decoded_sound::DecodedSound;
use crate::decode::sound_format::SoundFormat;

/// Sound for a scene's emitters: fully decoded, streamed from its bytes, still loading, or refused.
#[derive(Clone, Debug)]
pub(crate) enum BankedSound {
  Loading,
  Decoded(Arc<DecodedSound>),
  Streamed { bytes: Arc<[u8]>, format: SoundFormat },
  Refused(String),
}

impl BankedSound {
  /// Returns the number of channels, or `None` while the sound loads or once it is refused.
  pub(crate) fn get_channel_count(&self) -> Option<usize> {
    match self {
      Self::Decoded(sound) => Some(sound.get_channels().get_count()),
      Self::Streamed { format, .. } => Some(format.channels.get_count()),
      Self::Loading | Self::Refused(_) => None,
    }
  }

  /// Returns the bytes held in memory.
  pub(crate) fn get_size(&self) -> usize {
    match self {
      Self::Decoded(sound) => size_of_val(sound.get_samples()),
      Self::Streamed { bytes, .. } => bytes.len(),
      Self::Loading | Self::Refused(_) => 0,
    }
  }

  /// Returns whether only the bank holds the sound's data, so dropping it frees memory.
  pub(crate) fn is_unheld(&self) -> bool {
    match self {
      Self::Decoded(sound) => Arc::strong_count(sound) == 1,
      Self::Streamed { bytes, .. } => Arc::strong_count(bytes) == 1,
      // Neither holds bytes, so dropping one frees nothing. Kept, a loading sound is not requested twice, and a refused
      // one is not read again until its file's version changes.
      Self::Loading | Self::Refused(_) => false,
    }
  }
}
