use serde::Serialize;
use xray_thm::{ThmTextureParamChunk, ThmTextureType};
use xrf_editor_core::assets::AssetTextureShape;
use xrf_vfs::XrayLogicalPath;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;
use crate::describe::thm::texture::archive_thm_declared_size::ArchiveThmDeclaredSize;

/// Texture beside a descriptor.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmTexture {
  /// `.dds` file beside the descriptor, found by the descriptor's own path.
  pub reference: ArchiveReference,
  /// Shape from the header of that file, absent when it was not found or its header does not parse.
  pub shape: Option<AssetTextureShape>,
  /// Size the descriptor declares, present only when it differs from the file's.
  pub declared: Option<ArchiveThmDeclaredSize>,
}

impl ArchiveThmTexture {
  /// Finds the texture a descriptor describes and compares its size with the declared one.
  pub fn of(
    source: &ArchiveDescribeSource<'_>,
    name: &str,
    texture_type: ThmTextureType,
    parameters: Option<&ThmTextureParamChunk>,
  ) -> Self {
    let reference: ArchiveReference = match Self::find_sibling_path(name) {
      Some(path) => ArchiveReference::of_path(source, &path),
      None => ArchiveReference::unresolvable(name),
    };
    let shape: Option<AssetTextureShape> = reference
      .entry
      .as_deref()
      .and_then(|entry| source.get_texture_shape(entry));

    Self {
      declared: ArchiveThmDeclaredSize::of(texture_type, parameters, shape.as_ref()),
      reference,
      shape,
    }
  }

  /// Returns the path of the `.dds` beside a descriptor.
  fn find_sibling_path(name: &str) -> Option<String> {
    let path: XrayLogicalPath = XrayLogicalPath::new(name).ok()?;

    path.as_str().strip_suffix(".thm").map(|stem| format!("{stem}.dds"))
  }
}

#[cfg(test)]
mod tests {
  use super::ArchiveThmTexture;

  #[test]
  fn a_descriptor_names_the_texture_it_sits_beside() {
    assert_eq!(
      ArchiveThmTexture::find_sibling_path("textures\\act\\act_arm_1.thm").as_deref(),
      Some("textures\\act\\act_arm_1.dds")
    );
    assert_eq!(
      ArchiveThmTexture::find_sibling_path("Textures\\Act\\ACT_ARM_1.THM").as_deref(),
      Some("textures\\act\\act_arm_1.dds")
    );
  }
}
