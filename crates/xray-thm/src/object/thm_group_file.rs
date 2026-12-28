use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, open_file};

use crate::chunks::thm_chunks::ThmChunks;
use crate::chunks::thm_extra_chunk::ThmExtraChunk;
use crate::chunks::thm_thumbnail_chunk::ThmThumbnailChunk;
use crate::chunks::thm_trailing_bytes::ThmTrailingBytes;
use crate::thm_file::ThmFile;
use crate::thm_kind::ThmKind;

/// Thumbnail of an object group, `EGroupThumbnail` (`ECore/Editor/EThumbnailGroup.cpp`): the `.thm` beside a `.group`.
///
/// It holds a preview picture and the objects the group gathers. The SDK marks it with an object's type (`ETObject`),
/// so only its version and objects chunk tell the two apart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThmGroupFile {
  /// Preview picture; [`ThmThumbnailChunk::decode`] decodes it.
  pub thumbnail: ThmThumbnailChunk,
  /// Library names of the grouped objects.
  pub objects: Vec<String>,
  /// Chunks the reader did not take into a field.
  pub extra: Vec<ThmExtraChunk>,
  /// Bytes that known chunks hold past their fields.
  pub trailing: Vec<ThmTrailingBytes>,
}

impl ThmGroupFile {
  /// Only version `EGroupThumbnail::Load` accepts, `THM_GROUP_VERSION`.
  pub const VERSION: u16 = 0x0001;

  /// `ECustomThumbnail::ETObject`, which the SDK also gives a group's thumbnail.
  pub const THUMBNAIL_TYPE: u32 = 0;

  /// `THM_CHUNK_GROUPPARAM`: the objects' count, then their names.
  pub const OBJECTS_CHUNK_ID: u32 = 0x0001;

  /// Reads a group thumbnail from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or [`Self::read_from_chunk`] refuses it.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(open_file(
      path,
      "Group thumbnail was not read",
    )?)?)
  }

  /// Reads a group thumbnail from bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::read_from_chunk`] refuses the bytes.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads a group thumbnail as `EGroupThumbnail::Load` does.
  ///
  /// # Errors
  ///
  /// Returns an error, where the SDK fails or asserts, for a version other than [`Self::VERSION`], a type other than
  /// [`Self::THUMBNAIL_TYPE`], a missing preview or objects chunk, or a chunk too short for its fields.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut version: Option<u16> = None;
    let mut thumbnail_type: Option<u32> = None;
    let mut thumbnail: Option<ThmThumbnailChunk> = None;
    let mut objects: Option<Vec<String>> = None;
    let mut extra: Vec<ThmExtraChunk> = Vec::new();
    let mut trailing: Vec<ThmTrailingBytes> = Vec::new();

    for mut chunk in reader.read_children_including_compressed()? {
      let is_folded: bool = match chunk.id {
        ThmFile::VERSION_CHUNK_ID if version.is_none() => {
          version = Some(chunk.read_u16()?);
          true
        }
        id if ThmThumbnailChunk::matches(id) && thumbnail.is_none() => {
          thumbnail = Some(ThmThumbnailChunk::read(&mut chunk, id)?);
          true
        }
        ThmFile::THUMBNAIL_TYPE_CHUNK_ID if thumbnail_type.is_none() => {
          thumbnail_type = Some(chunk.read_u32()?);
          true
        }
        Self::OBJECTS_CHUNK_ID if objects.is_none() => {
          let count: u32 = chunk.read_u32()?;

          objects = Some(
            (0..count)
              .map(|_| chunk.read_w1251_string())
              .collect::<XrfResult<_>>()?,
          );
          true
        }
        _ => false,
      };

      ThmChunks::keep_rest(&mut chunk, is_folded, &mut extra, &mut trailing)?;
    }

    ThmKind::Group.require(version, thumbnail_type)?;

    Ok(Self {
      thumbnail: thumbnail.ok_or_else(|| XrfError::invalid("Group thumbnail carries no preview"))?,
      objects: objects.ok_or_else(|| XrfError::invalid("Group thumbnail carries no objects"))?,
      extra,
      trailing,
    })
  }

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
  /// Returns an error when the object count exceeds a `u32`, or the writer fails.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();

    self.write_to(&mut bytes)?;

    Ok(bytes)
  }

  /// Writes the thumbnail in the order of `EGroupThumbnail::Save`, then every chunk kept as read.
  ///
  /// # Errors
  ///
  /// Returns an error when the object count exceeds a `u32`, or the writer fails.
  pub fn write_to(&self, destination: &mut dyn Write) -> XrfResult {
    let trailing: &[ThmTrailingBytes] = &self.trailing;

    ThmChunks::write(destination, ThmFile::VERSION_CHUNK_ID, trailing, |writer| {
      Ok(writer.write_u16(Self::VERSION)?)
    })?;
    ThmChunks::write(destination, self.thumbnail.to_chunk_id(), trailing, |writer| {
      self.thumbnail.write(writer)
    })?;
    ThmChunks::write(destination, ThmFile::THUMBNAIL_TYPE_CHUNK_ID, trailing, |writer| {
      Ok(writer.write_u32(Self::THUMBNAIL_TYPE)?)
    })?;
    ThmChunks::write(destination, Self::OBJECTS_CHUNK_ID, trailing, |writer| {
      writer.write_u32(u32::narrow(self.objects.len(), "group thumbnail objects")?)?;

      for object in &self.objects {
        writer.write_w1251_string(object)?;
      }

      Ok(())
    })?;

    ThmChunks::write_extra(destination, &self.extra)
  }
}
