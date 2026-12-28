use serde::Serialize;
use xray_thm::ThmMaterialChunk;

/// Shading declaration of a texture descriptor, `THM_CHUNK_MATERIAL`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveThmMaterial {
  /// Names of the two lighting models the surface blends.
  pub label: String,
  pub value: u32,
  /// Position between the two models.
  pub weight: f32,
}

impl ArchiveThmMaterial {
  pub fn of(material: &ThmMaterialChunk) -> Self {
    Self {
      label: material.material.label(),
      value: material.material.into(),
      weight: material.weight,
    }
  }
}
