use xrf_visual::SectorSurface;

/// Key that spawned models share a surface by: its shader and base texture.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticModelSurfaceKey {
  shader: Option<String>,
  texture: Option<String>,
}

impl StaticModelSurfaceKey {
  pub(crate) fn of(surface: &SectorSurface) -> Self {
    Self {
      shader: surface.shader_name.clone(),
      texture: surface.texture_name.clone(),
    }
  }
}
