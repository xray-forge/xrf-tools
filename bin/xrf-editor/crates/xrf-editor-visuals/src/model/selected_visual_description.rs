use serde::Serialize;
use xrf_collections::HashMap;
use xrf_editor_core::assets::{AssetSource, AssetTextureDescriptor};
use xrf_material_xray_import::{XrayMaterialDescriptor, XraySurfaceDescriptor};
use xrf_vfs::{XrayAsset, XrayRoots};
use xrf_visual::{VisualDependencies, VisualDescription};

use crate::model::SelectedObjectDescription;

/// Contents of an opened visual and its source, described once at the open.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedVisualDescription {
  pub source: AssetSource,
  /// Roots the visual was opened in, which later reads search.
  pub roots: XrayRoots,
  pub description: VisualDescription,
  /// Resolution of the visual's own references, made at the open.
  pub dependencies: VisualDependencies,
  /// Located texture files, keyed by logical path.
  pub textures: HashMap<String, AssetTextureDescriptor>,
  /// Materials the renderer builds for each declared texture, keyed by the reference as the mesh declares it.
  pub materials: HashMap<String, XrayMaterialDescriptor>,
  /// Draw description of each submesh, in the model's order.
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// A `textures.ltx` in the searched roots, or null; its declarations are not read.
  pub textures_ltx: Option<XrayAsset>,
  /// Contents of the SDK object the model was compiled from, or null for a compiled model.
  pub object: Option<SelectedObjectDescription>,
}
