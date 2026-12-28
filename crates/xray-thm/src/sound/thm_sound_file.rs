use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, XrayRead, XrayWrite};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, open_file};

use crate::chunks::thm_chunks::ThmChunks;
use crate::chunks::thm_extra_chunk::ThmExtraChunk;
use crate::chunks::thm_trailing_bytes::ThmTrailingBytes;
use crate::thm_file::ThmFile;
use crate::thm_kind::ThmKind;

/// Thumbnail of a sound, `ESoundThumbnail` (`ECore/Editor/EThumbnailSound.cpp`): the `.thm` beside a source `.wav`
/// under the SDK's `$sounds$`.
///
/// It holds the parameters `CSoundManager::MakeGameSound` encodes the game `.ogg` with. The game reads them from the
/// `.ogg`'s own comment instead.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmSoundFile {
  /// Vorbis quality of the encoded game sound, `m_fQuality`.
  pub quality: f32,
  /// Distance within which the sound plays at full volume, in metres.
  pub min_distance: f32,
  /// Distance past which the sound is not heard, in metres.
  pub max_distance: f32,
  /// Sound type for the AI, an `ESoundTypes` mask.
  pub game_type: u32,
  /// `THM_CHUNK_SOUNDPARAM2`, absent in older thumbnails; see [`Self::get_base_volume`].
  pub base_volume: Option<f32>,
  /// `THM_CHUNK_SOUND_AI_DIST`, absent in older thumbnails; see [`Self::get_max_ai_distance`].
  pub max_ai_distance: Option<f32>,
  /// Chunks the reader did not take into a field.
  pub extra: Vec<ThmExtraChunk>,
  /// Bytes that known chunks hold past their fields.
  pub trailing: Vec<ThmTrailingBytes>,
}

impl ThmSoundFile {
  /// Only version `ESoundThumbnail::Load` accepts, `THM_SOUND_VERSION`.
  pub const VERSION: u16 = 0x0014;

  /// `ECustomThumbnail::ETSound`.
  pub const THUMBNAIL_TYPE: u32 = 2;

  /// `THM_CHUNK_SOUNDPARAM`: quality, minimum and maximum distance, game type.
  pub const PARAMETERS_CHUNK_ID: u32 = 0x1000;

  /// `THM_CHUNK_SOUNDPARAM2`: base volume.
  pub const BASE_VOLUME_CHUNK_ID: u32 = 0x1001;

  /// `THM_CHUNK_SOUND_AI_DIST`: maximum AI distance.
  pub const MAX_AI_DISTANCE_CHUNK_ID: u32 = 0x1002;

  /// Base volume of a thumbnail without the chunk, as the SDK's constructor sets it.
  pub const DEFAULT_BASE_VOLUME: f32 = 1.0;

  /// Creates a thumbnail with the values of `ESoundThumbnail`'s constructor.
  pub fn new_sound() -> Self {
    Self {
      quality: 0.0,
      min_distance: 1.0,
      max_distance: 300.0,
      game_type: 0,
      base_volume: Some(Self::DEFAULT_BASE_VOLUME),
      max_ai_distance: Some(300.0),
      extra: Vec::new(),
      trailing: Vec::new(),
    }
  }

  /// Returns the base volume the SDK encodes the sound with: the stored one, or 1 where it is absent.
  pub fn get_base_volume(&self) -> f32 {
    self.base_volume.unwrap_or(Self::DEFAULT_BASE_VOLUME)
  }

  /// Returns the maximum AI distance the SDK encodes the sound with: the stored one, or the maximum distance where it
  /// is absent, as `ESoundThumbnail::Load` reads it.
  pub fn get_max_ai_distance(&self) -> f32 {
    self.max_ai_distance.unwrap_or(self.max_distance)
  }
}

impl ThmSoundFile {
  /// Reads a sound thumbnail from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or [`Self::read_from_chunk`] refuses it.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(open_file(
      path,
      "Sound thumbnail was not read",
    )?)?)
  }

  /// Reads a sound thumbnail from bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::read_from_chunk`] refuses the bytes.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a sound thumbnail as `ESoundThumbnail::Load` does.
  ///
  /// # Errors
  ///
  /// Returns an error, where the SDK fails or asserts, for a version other than [`Self::VERSION`], a type other than
  /// [`Self::THUMBNAIL_TYPE`], a missing parameter chunk, or a chunk too short for its fields.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut version: Option<u16> = None;
    let mut thumbnail_type: Option<u32> = None;
    let mut parameters: Option<(f32, f32, f32, u32)> = None;
    let mut file: Self = Self {
      base_volume: None,
      max_ai_distance: None,
      ..Self::new_sound()
    };

    for mut chunk in reader.read_children()? {
      let is_folded: bool = match chunk.id {
        ThmFile::VERSION_CHUNK_ID if version.is_none() => {
          version = Some(chunk.read_u16()?);
          true
        }
        ThmFile::THUMBNAIL_TYPE_CHUNK_ID if thumbnail_type.is_none() => {
          thumbnail_type = Some(chunk.read_u32()?);
          true
        }
        Self::PARAMETERS_CHUNK_ID if parameters.is_none() => {
          parameters = Some((
            chunk.read_f32()?,
            chunk.read_f32()?,
            chunk.read_f32()?,
            chunk.read_u32()?,
          ));
          true
        }
        Self::BASE_VOLUME_CHUNK_ID if file.base_volume.is_none() => {
          file.base_volume = Some(chunk.read_f32()?);
          true
        }
        Self::MAX_AI_DISTANCE_CHUNK_ID if file.max_ai_distance.is_none() => {
          file.max_ai_distance = Some(chunk.read_f32()?);
          true
        }
        _ => false,
      };

      ThmChunks::keep_rest(&mut chunk, is_folded, &mut file.extra, &mut file.trailing)?;
    }

    ThmKind::Sound.require(version, thumbnail_type)?;

    let (quality, min_distance, max_distance, game_type) =
      parameters.ok_or_else(|| XrfError::invalid("Sound thumbnail carries no sound parameters"))?;

    Ok(Self {
      quality,
      min_distance,
      max_distance,
      game_type,
      ..file
    })
  }
}

impl ThmSoundFile {
  /// Writes the thumbnail to a path, creating the directories leading to it.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    Ok(StagedFile::write_creating_directories(
      path.as_ref(),
      &self.write_to_bytes()?,
    )?)
  }

  /// Returns the thumbnail as the bytes of a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    self.write_to(&mut bytes)?;

    Ok(bytes)
  }

  /// Writes the thumbnail in the order of `ESoundThumbnail::Save`, then every chunk kept as read.
  ///
  /// The base volume and maximum AI distance are written only where present.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write_to(&self, destination: &mut dyn Write) -> XrfResult {
    let trailing: &[ThmTrailingBytes] = &self.trailing;

    ThmChunks::write(destination, ThmFile::VERSION_CHUNK_ID, trailing, |writer| {
      Ok(writer.write_u16(Self::VERSION)?)
    })?;
    ThmChunks::write(destination, ThmFile::THUMBNAIL_TYPE_CHUNK_ID, trailing, |writer| {
      Ok(writer.write_u32(Self::THUMBNAIL_TYPE)?)
    })?;
    ThmChunks::write(destination, Self::PARAMETERS_CHUNK_ID, trailing, |writer| {
      writer.write_f32(self.quality)?;
      writer.write_f32(self.min_distance)?;
      writer.write_f32(self.max_distance)?;
      writer.write_u32(self.game_type)?;

      Ok(())
    })?;

    if let Some(base_volume) = self.base_volume {
      ThmChunks::write(destination, Self::BASE_VOLUME_CHUNK_ID, trailing, |writer| {
        Ok(writer.write_f32(base_volume)?)
      })?;
    }

    if let Some(max_ai_distance) = self.max_ai_distance {
      ThmChunks::write(destination, Self::MAX_AI_DISTANCE_CHUNK_ID, trailing, |writer| {
        Ok(writer.write_f32(max_ai_distance)?)
      })?;
    }

    ThmChunks::write_extra(destination, &self.extra)
  }
}
