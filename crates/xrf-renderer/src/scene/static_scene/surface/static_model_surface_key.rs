use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;

/// Key that spawned models share a surface by: its shader, its base texture and the texture of its material.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticModelSurfaceKey {
  shader: Option<String>,
  texture: Option<String>,
  /// Texture that the bump and the detail go by. It is not the base texture when a model brings a picture for that.
  material: Option<String>,
}

impl StaticModelSurfaceKey {
  pub(crate) fn of(request: &StaticSurfaceRequest<'_>) -> Self {
    Self {
      shader: request.surface.shader_name.clone(),
      texture: request.surface.texture_name.clone(),
      material: request.descriptor.and_then(|it| it.textures.first().cloned()),
    }
  }
}
