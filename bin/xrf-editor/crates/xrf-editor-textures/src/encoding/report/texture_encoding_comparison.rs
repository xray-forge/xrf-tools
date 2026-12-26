use serde::Serialize;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;
use xrf_job::JobOutcome;

use crate::encoding::{TextureEncodingCurrent, TextureEncodingReport};

/// Comparison of every candidate format with one reading of a document's texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureEncodingComparison {
  /// Document holding the encodes, which a save names.
  pub document_id: SessionId,
  /// Display name of the texture.
  pub reference: String,
  /// Stamp of the compared reading, or `None` for a texture without its own file.
  pub read: Option<FileStamp>,
  /// Whether the document keeps the original pixels, so a later save can write them back.
  pub is_kept: bool,
  /// Whether every candidate was encoded, or the run was cancelled.
  pub outcome: JobOutcome,
  pub current: TextureEncodingCurrent,
  /// Encoded candidates, in the order of `DdsEncodeCandidate::ALL`.
  pub candidates: Vec<TextureEncodingReport>,
}
