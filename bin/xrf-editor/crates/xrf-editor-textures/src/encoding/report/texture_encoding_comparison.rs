use serde::Serialize;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;
use xrf_job::JobOutcome;

use crate::encoding::{TextureEncodingCurrent, TextureEncodingReport};

/// Every candidate weighed against one reading of a document's texture, with the pixels read for a baseline.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureEncodingComparison {
  /// The document holding the encodes, which a save names to claim one.
  pub document_id: SessionId,
  /// What to call the texture the encodes were made from.
  pub reference: String,
  /// The stamp of the reading weighed, or `None` for a texture with no file of its own.
  pub read: Option<FileStamp>,
  /// Whether the document keeps that reading's pixels, so a save that replaced them can write them back.
  pub is_kept: bool,
  /// Whether every candidate was weighed or the run stopped because it was asked to.
  pub outcome: JobOutcome,
  pub current: TextureEncodingCurrent,
  /// The candidates weighed, in the order `DdsEncodeCandidate::ALL` lists them, cheapest first.
  pub candidates: Vec<TextureEncodingReport>,
}
