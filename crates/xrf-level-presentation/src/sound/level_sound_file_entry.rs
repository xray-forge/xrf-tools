use xrf_vfs::XrayInputAnswer;
use xrf_world::WorldSoundInfo;

/// Kept read of a sound file, valid while a snapshot finds the file at the same source and revision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelSoundFileEntry {
  /// Source and revision read; `None` when the reference is not a logical path.
  pub answer: Option<XrayInputAnswer>,
  /// Load-time info the engine reads; `None` when missing or not a loadable sound.
  pub info: Option<WorldSoundInfo>,
}
