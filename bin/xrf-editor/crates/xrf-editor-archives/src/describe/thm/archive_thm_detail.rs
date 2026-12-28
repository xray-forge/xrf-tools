use serde::Serialize;
use xray_thm::{ThmDetailChunk, ThmDetailUsage};
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// Detail texture of a texture descriptor, `THM_CHUNK_DETAIL_EXT`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmDetail {
  pub scale: f32,
  /// Detail texture, absent when the chunk names none.
  pub texture: Option<ArchiveReference>,
  /// SDK names of the flags that enable the detail texture.
  pub enabled_by: Vec<String>,
}

impl ArchiveThmDetail {
  /// Describes the detail chunk and resolves its texture.
  ///
  /// `usage` is the result of [`ThmFile::used_detail_usage`](xray_thm::ThmFile::used_detail_usage), which knows the
  /// flags that enable a detail texture in the engine.
  pub fn of(source: &ArchiveDescribeSource<'_>, detail: &ThmDetailChunk, usage: Option<ThmDetailUsage>) -> Self {
    Self {
      scale: detail.scale,
      texture: (!detail.name.is_empty()).then(|| ArchiveReference::resolve(source, XrayAssetType::Dds, &detail.name)),
      enabled_by: usage
        .map_or(&[][..], ThmDetailUsage::get_flags)
        .iter()
        .map(|flag| flag.label().to_owned())
        .collect(),
    }
  }
}
