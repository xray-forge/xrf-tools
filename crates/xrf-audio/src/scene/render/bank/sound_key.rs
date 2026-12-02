use std::sync::Arc;

/// Sound key: source scope, reference and file version.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct SoundKey {
  pub(crate) scope: Arc<str>,
  pub(crate) reference: Arc<str>,
  /// File version when the sound was requested ([`crate::AudioAssetSource::get_sound_version`]).
  pub(crate) version: Option<u64>,
}
