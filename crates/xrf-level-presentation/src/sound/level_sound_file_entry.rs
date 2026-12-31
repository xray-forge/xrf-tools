use xrf_vfs::XrayInputAnswer;
use xrf_world::WorldSoundInfo;

/// Kept read of a sound file, valid while a snapshot finds it and the file beside it at the same source and revision.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelSoundFileEntry {
  /// Source and revision of each file the sound can be; `None` when the reference is not a logical path.
  pub answers: Option<Vec<XrayInputAnswer>>,
  /// Source and revision of the file beside the sound, which may be missing. A sound named by a full path has none.
  pub sidecar: Option<XrayInputAnswer>,
  /// Length, channels and settings; `None` when missing or not a loadable sound.
  pub info: Option<WorldSoundInfo>,
}
