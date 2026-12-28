use serde::Serialize;
use xray_thm::ThmThumbnailChunk;

/// Preview picture of a texture descriptor, `THM_CHUNK_DATA`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmThumbnail {
  /// Whether the payload is the engine's own compressed stream, as in every known file.
  pub is_compressed: bool,
  pub size: u64,
}

impl ArchiveThmThumbnail {
  pub fn of(thumbnail: &ThmThumbnailChunk) -> Self {
    Self {
      is_compressed: thumbnail.is_compressed,
      size: thumbnail.data.len() as u64,
    }
  }
}
