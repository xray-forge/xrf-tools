use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, XrayRead};
use xrf_error::{XrfError, XrfResult};

use crate::object::thm_group_file::ThmGroupFile;
use crate::object::thm_object_file::ThmObjectFile;
use crate::sound::thm_sound_file::ThmSoundFile;
use crate::thm_file::ThmFile;

/// Subject of a `.thm`, which decides its reader.
///
/// It is the SDK's `ECustomThumbnail::THMType` together with the version, since a group's thumbnail carries an object's
/// type, and kinds share chunk ids that mean different things.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThmKind {
  /// Texture descriptor, [`ThmFile`], the only kind the engine reads.
  Texture,
  /// Object thumbnail, [`ThmObjectFile`].
  Object,
  /// Object group thumbnail, [`ThmGroupFile`].
  Group,
  /// Sound thumbnail, [`ThmSoundFile`].
  Sound,
}

impl ThmKind {
  /// Every kind, in the order of `THMType`, with the group after the object.
  pub const ALL: [Self; 4] = [Self::Object, Self::Group, Self::Texture, Self::Sound];

  /// Returns the only version the SDK's reader of this kind accepts.
  pub const fn get_version(self) -> u16 {
    match self {
      Self::Texture => ThmFile::VERSION,
      Self::Object => ThmObjectFile::VERSION,
      Self::Group => ThmGroupFile::VERSION,
      Self::Sound => ThmSoundFile::VERSION,
    }
  }

  /// Returns the thumbnail type of this kind, which a group shares with an object.
  pub const fn get_thumbnail_type(self) -> u32 {
    match self {
      Self::Texture => ThmFile::THUMBNAIL_TYPE_TEXTURE,
      Self::Object => ThmObjectFile::THUMBNAIL_TYPE,
      Self::Group => ThmGroupFile::THUMBNAIL_TYPE,
      Self::Sound => ThmSoundFile::THUMBNAIL_TYPE,
    }
  }

  /// Returns the subject of this kind for an error message.
  const fn get_subject(self) -> &'static str {
    match self {
      Self::Texture => "a texture",
      Self::Object => "an object",
      Self::Group => "a group",
      Self::Sound => "a sound",
    }
  }

  /// Checks that a thumbnail declares this kind's version and type, both of which the SDK's `Load` insists on.
  ///
  /// # Errors
  ///
  /// Returns an error naming the kind when either is missing or not this kind's.
  pub(crate) fn require(self, version: Option<u16>, thumbnail_type: Option<u32>) -> XrfResult {
    let expected_version: u16 = self.get_version();
    let expected_type: u32 = self.get_thumbnail_type();
    let subject: &str = self.get_subject();

    if version != Some(expected_version) {
      return Err(XrfError::invalid(format!(
        "Thumbnail version {version:?} is not {expected_version:#06x}, the only one the SDK reads for {subject}"
      )));
    }

    if thumbnail_type != Some(expected_type) {
      return Err(XrfError::invalid(format!(
        "Thumbnail of type {thumbnail_type:?} is not {subject}'s, which is {expected_type}"
      )));
    }

    Ok(())
  }

  /// Returns the kind the version and type chunks declare, or `None` where either is missing or no SDK reader accepts
  /// the pair.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a chunk tree, or a version or type chunk is too short.
  pub fn detect(bytes: Vec<u8>) -> XrfResult<Option<Self>> {
    Self::detect_in(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Detects the kind as [`Self::detect`] does, from a chunk reader.
  ///
  /// # Errors
  ///
  /// Returns an error when a version or type chunk is too short.
  pub fn detect_in<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Option<Self>> {
    let mut version: Option<u16> = None;
    let mut thumbnail_type: Option<u32> = None;

    for mut chunk in reader.read_children_including_compressed()? {
      match chunk.id {
        ThmFile::VERSION_CHUNK_ID if version.is_none() => version = Some(chunk.read_u16()?),
        ThmFile::THUMBNAIL_TYPE_CHUNK_ID if thumbnail_type.is_none() => thumbnail_type = Some(chunk.read_u32()?),
        _ => {}
      }
    }

    let (Some(version), Some(thumbnail_type)) = (version, thumbnail_type) else {
      return Ok(None);
    };

    Ok(
      Self::ALL
        .into_iter()
        .find(|kind| kind.get_version() == version && kind.get_thumbnail_type() == thumbnail_type),
    )
  }
}
