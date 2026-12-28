use serde::Serialize;
use xray_editable_level::EditableSectorItem;

/// Mesh held by a sector: the scene object's name and the name of one of its meshes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneSectorItem {
  pub object: String,
  pub mesh: String,
}

impl From<&EditableSectorItem> for SceneSectorItem {
  fn from(item: &EditableSectorItem) -> Self {
    Self {
      object: item.object.clone(),
      mesh: item.mesh.clone(),
    }
  }
}
