use serde::Serialize;

use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_submesh::VisualSubmesh;
use crate::data::visual::skeleton::visual_bone::VisualBone;

/// Contents of a packed visual, without the buffer itself.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualDescription {
  pub version: u8,
  pub model_type: u8,
  pub model_type_label: String,
  pub shader_id: u16,
  /// Source object of the OGF, when the file records one.
  pub source_file: Option<String>,
  /// Extent the header declares, in renderer space.
  pub declared_bounds: VisualBounds,
  /// Extent of the packed geometry; absent when no submesh produced any.
  pub computed_bounds: Option<VisualBounds>,
  pub submeshes: Vec<VisualSubmesh>,
  pub bones: Vec<VisualBone>,
  /// Logical paths of the OMF files this visual plays motions from.
  pub motion_refs: Vec<String>,
  /// Names of the motions stored in the visual itself.
  pub embedded_motions: Vec<String>,
  pub buffer_length: u32,
}
