use serde::{Deserialize, Serialize};

/// Layout of the X-Ray parameter block in a sound's first Vorbis comment, given by its leading `u32`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum XraySoundCommentVersion {
  /// Minimum and maximum distance and game type.
  V1,
  /// Adds the base volume.
  V2,
  /// Adds the maximum AI distance.
  V3,
}

impl XraySoundCommentVersion {
  /// Version `CSoundManager::MakeGameSound` writes, `OGG_COMMENT_VERSION`.
  pub const CURRENT: Self = Self::V3;

  /// Bytes of the leading `u32`.
  pub(crate) const SIZE: usize = size_of::<u32>();

  /// Returns the version for a leading `u32`, or `None` for one `CSoundRender_Source::LoadWave` does not read.
  pub const fn from_code(code: u32) -> Option<Self> {
    match code {
      0x0001 => Some(Self::V1),
      0x0002 => Some(Self::V2),
      0x0003 => Some(Self::V3),
      _ => None,
    }
  }

  /// Returns the version of the parameter block in a comment, or `None` when the engine would not read one.
  ///
  /// That includes a comment shorter than its `u32`, which some re-encoded sounds carry: a release `LoadWave` reads
  /// past its end, finds no known version and plays the sound with its defaults.
  pub(crate) fn read(comment: &[u8]) -> Option<Self> {
    Self::from_code(u32::from_le_bytes(comment.get(..Self::SIZE)?.try_into().ok()?))
  }

  /// Returns the leading `u32` of a comment of this version.
  pub const fn get_code(self) -> u32 {
    match self {
      Self::V1 => 0x0001,
      Self::V2 => 0x0002,
      Self::V3 => 0x0003,
    }
  }
}
