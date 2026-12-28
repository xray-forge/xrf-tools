use serde::Serialize;
use xray_editable_object::{EditableMesh, EditableSurface};

/// Surface of an object as authored, including the parts its OGF drops.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedObjectSurface {
  pub name: String,
  pub texture: String,
  /// Engine shader, which the OGF keeps.
  pub shader: String,
  /// Shader the level compiler lights the surface by, which the OGF drops.
  pub compiler_shader: String,
  /// Game material, which sets impact sounds and breaking; the OGF drops it.
  pub game_material: String,
  pub is_two_sided: bool,
  /// Faces drawn with this surface, over every mesh.
  pub face_count: u32,
}

impl SelectedObjectSurface {
  /// Describes `surface`, counting its faces over `meshes`.
  pub fn of(surface: &EditableSurface, meshes: &[EditableMesh]) -> Self {
    let face_count: usize = meshes
      .iter()
      .flat_map(|mesh| &mesh.surface_faces)
      .filter(|faces| faces.surface == surface.name)
      .map(|faces| faces.faces.len())
      .sum();

    Self {
      name: surface.name.clone(),
      texture: surface.texture.clone(),
      shader: surface.shader.clone(),
      compiler_shader: surface.compiler_shader.clone(),
      game_material: surface.game_material.clone(),
      is_two_sided: surface.is_two_sided(),
      face_count: u32::try_from(face_count).unwrap_or(u32::MAX),
    }
  }
}
