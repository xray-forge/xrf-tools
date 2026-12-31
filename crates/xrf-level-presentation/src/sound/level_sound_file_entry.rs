use xrf_vfs::XrayInputAnswer;
use xrf_world::WorldSoundInfo;

/// Kept read of a sound file, valid while a snapshot finds it at the same source and revision.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelSoundFileEntry {
  /// Source and revision of each file the sound can be; `None` when the reference is not a logical path.
  pub answers: Option<Vec<XrayInputAnswer>>,
  /// Length, channels and settings; `None` when missing or not a loadable sound.
  pub info: Option<WorldSoundInfo>,
}
