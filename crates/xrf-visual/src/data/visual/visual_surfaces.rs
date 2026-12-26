use xrf_material::{XraySurfaceDescriptor, XraySurfaceResolver};

use crate::data::visual::visual_description::VisualDescription;

/// Surfaces of a packed model's submeshes, for a game visual or a compiled editable object.
pub struct VisualSurfaces;

impl VisualSurfaces {
  /// Resolves the surface of each submesh from its shader and texture, indexed by submesh.
  pub fn describe(resolver: &XraySurfaceResolver, description: &VisualDescription) -> Vec<XraySurfaceDescriptor> {
    description
      .submeshes
      .iter()
      .map(|submesh| {
        // The engine compiles a submesh's shader against the one texture it names.
        let textures: Vec<String> = submesh.texture_name.clone().into_iter().collect();

        resolver.describe(submesh.shader_name.as_deref().unwrap_or_default(), &textures)
      })
      .collect()
  }
}
