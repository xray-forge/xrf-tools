use serde::{Deserialize, Serialize};
use xrf_dds::{DdsMipFilter, DdsMipmaps};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::FileStamp;
use xrf_editor_core::session::SessionId;
use xrf_texture::TextureEncodingQuality;

/// What a format comparison was asked to weigh.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TexturesCompareRequest {
  /// The document of the texture, which keeps what is weighed.
  pub document_id: SessionId,
  /// The reading whose pixels are weighed, by the stamp it was read under: as the document keeps it, or as the file
  /// holds it, which must still be that reading.
  pub read: Option<FileStamp>,
  /// Kernel the chain is reduced with, by its SDK name, or `None` to weigh the base level alone.
  pub mip_filter: Option<String>,
  pub quality: TextureEncodingQuality,
}

impl TexturesCompareRequest {
  /// The chain every candidate is weighed over.
  ///
  /// # Errors
  ///
  /// Returns an error naming the kernel when it is not one of the fourteen.
  pub(crate) fn to_mipmaps(&self) -> TauriResult<DdsMipmaps> {
    match self.mip_filter.as_deref() {
      None => Ok(DdsMipmaps::Disabled),
      Some(label) => DdsMipFilter::from_label(label)
        .map(DdsMipmaps::Filtered)
        .ok_or_else(|| format!("Unexpected mip filter '{label}'")),
    }
  }
}
