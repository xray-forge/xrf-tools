use serde::Serialize;
use xray_thm::{ThmFile, ThmTextureParamChunk};
use xrf_error::XrfResult;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;
use crate::describe::thm::archive_thm_bump::ArchiveThmBump;
use crate::describe::thm::archive_thm_detail::ArchiveThmDetail;
use crate::describe::thm::archive_thm_material::ArchiveThmMaterial;
use crate::describe::thm::file::ArchiveThmFile;
use crate::describe::thm::parameters::ArchiveThmParameters;
use crate::describe::thm::texture::{ArchiveThmTexture, ArchiveThmTextureType};

/// Description of one texture descriptor.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmDescription {
  pub texture: ArchiveThmTexture,
  pub texture_type: ArchiveThmTextureType,
  pub bump: Option<ArchiveThmBump>,
  pub detail: Option<ArchiveThmDetail>,
  /// Normal map that the bump generator uses instead of deriving one, absent when the file names none.
  pub external_normal_map: Option<ArchiveReference>,
  pub material: Option<ArchiveThmMaterial>,
  pub parameters: Option<ArchiveThmParameters>,
  /// Mip level the converter starts fading from, `fade_delay` (`ETextureParams.h:88`).
  pub fade_delay: Option<u8>,
  pub file: ArchiveThmFile,
}

impl ArchiveThmDescription {
  /// Reads the texture descriptor of an entry and resolves the files it names.
  ///
  /// Unknown chunks are listed as extra chunks and do not fail the read.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a texture descriptor.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    // todo: Describe the SDK's object, group and sound thumbnails as their own kinds through `ThmKind::detect` and
    //  their readers, rather than as a texture descriptor whose chunk ids they reuse.
    let file: ThmFile = ThmFile::read_from_bytes(source.read_bytes(name)?)?;
    let parameters: Option<&ThmTextureParamChunk> = file.texture_param.as_ref();

    Ok(Self {
      texture: ArchiveThmTexture::of(source, name, file.texture_type(), parameters),
      texture_type: ArchiveThmTextureType::of(&file),
      bump: file.bump.as_ref().map(|bump| ArchiveThmBump::of(source, bump)),
      detail: file
        .detail
        .as_ref()
        .map(|detail| ArchiveThmDetail::of(source, detail, file.used_detail_usage())),
      external_normal_map: file
        .ext_normal_map_name
        .as_deref()
        .filter(|name| !name.is_empty())
        .map(|name| ArchiveReference::resolve(source, XrayAssetType::Dds, name)),
      material: file.material.as_ref().map(ArchiveThmMaterial::of),
      parameters: parameters.map(ArchiveThmParameters::of),
      fade_delay: file.fade_delay,
      file: ArchiveThmFile::of(&file),
    })
  }
}
