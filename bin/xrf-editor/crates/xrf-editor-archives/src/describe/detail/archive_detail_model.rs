use serde::Serialize;
use xray_level::DetailModel;
use xrf_error::XrfResult;
use xrf_vfs::XrayAssetType;

use crate::describe::description::{ArchiveBounds, ArchiveReference};
use crate::describe::source::ArchiveDescribeSource;

/// Description of one detail object.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDetailModel {
  /// Blender of the object, a definition in `shaders.xr`, so it is text and not a file reference.
  pub shader: String,
  /// Texture of the object, absent when it names none.
  pub texture: Option<ArchiveReference>,
  pub min_scale: f32,
  pub max_scale: f32,
  /// Whether the renderer sways the object in the wind, that is, `DO_NO_WAVING` is not set.
  pub is_waving: bool,
  /// Bits of the flag word without a known name.
  pub unnamed_flags: u32,
  pub vertices: usize,
  pub triangles: usize,
  /// Extent of the mesh before a slot's scale applies, absent for a model without a mesh.
  pub bounds: Option<ArchiveBounds>,
}

impl ArchiveDetailModel {
  /// Reads the standalone detail object, a `.dm`, of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, its mesh does not fill the payload, or its index count is not a
  /// multiple of three.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    Ok(Self::of(
      source,
      &DetailModel::read_from_bytes(source.read_bytes(name)?)?,
    ))
  }

  /// Describes one detail object and resolves its texture.
  pub fn of(source: &ArchiveDescribeSource<'_>, model: &DetailModel) -> Self {
    Self {
      shader: model.shader.clone(),
      texture: (!model.texture.is_empty())
        .then(|| ArchiveReference::resolve(source, XrayAssetType::Dds, &model.texture)),
      min_scale: model.min_scale,
      max_scale: model.max_scale,
      is_waving: model.is_waving(),
      unnamed_flags: model.flags & !DetailModel::NO_WAVING,
      vertices: model.vertices.len(),
      triangles: model.get_triangles_count(),
      bounds: model.get_bounds().as_ref().map(ArchiveBounds::of),
    }
  }
}
