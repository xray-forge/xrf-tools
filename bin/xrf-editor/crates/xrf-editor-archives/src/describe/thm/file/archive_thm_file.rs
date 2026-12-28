use serde::Serialize;
use xray_thm::ThmFile;

use crate::describe::thm::file::archive_thm_thumbnail::ArchiveThmThumbnail;

/// Technical facts of a descriptor file: its version, kind, thumbnail and unread chunks.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmFile {
  pub version: Option<u16>,
  /// Whether `ETextureThumbnail::Load` accepts the version.
  pub is_supported_version: bool,
  /// Kind of asset the thumbnail belongs to; `1` is a texture, the only kind this describer reads.
  pub thumbnail_type: Option<u32>,
  pub thumbnail: Option<ArchiveThmThumbnail>,
  /// Ids of the chunks the reader did not take into a field, in reading order.
  pub extra_chunks: Vec<u32>,
  /// Ids of the chunks with bytes past their fields, which no engine reads, in reading order.
  pub trailing_chunks: Vec<u32>,
}

impl ArchiveThmFile {
  pub fn of(file: &ThmFile) -> Self {
    Self {
      version: file.version,
      is_supported_version: file.is_supported_version(),
      thumbnail_type: file.thumbnail_type,
      thumbnail: file.thumbnail.as_ref().map(ArchiveThmThumbnail::of),
      extra_chunks: file.extra.iter().map(|chunk| chunk.id).collect(),
      trailing_chunks: file.trailing.iter().map(|trailing| trailing.id).collect(),
    }
  }
}
