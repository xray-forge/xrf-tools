use serde::{Deserialize, Serialize};
use xrf_dds::{DdsMipFilter, DdsMipmaps};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;
use xrf_texture::TextureEncodingQuality;

/// Request to compare the candidate formats of a texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesCompareRequest {
  /// Document of the texture, which keeps the results.
  pub document_id: SessionId,
  /// Stamp of the reading to compare. The document must keep it, or the file must still match it.
  pub read: Option<FileStamp>,
  /// SDK name of the mip filter kernel, or `None` to compare the base level alone.
  pub mip_filter: Option<String>,
  pub quality: TextureEncodingQuality,
}

impl TexturesCompareRequest {
  /// Returns the mip chain settings for every candidate.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is not one of the fourteen kernels.
  pub(crate) fn to_mipmaps(&self) -> TauriResult<DdsMipmaps> {
    match self.mip_filter.as_deref() {
      None => Ok(DdsMipmaps::Disabled),
      Some(label) => DdsMipFilter::from_label(label)
        .map(DdsMipmaps::Filtered)
        .ok_or_else(|| format!("Unexpected mip filter '{label}'")),
    }
  }
}
