use xrf_renderer_contract::{StaticSectorImpostorSurface, StaticSectorSurface};

/// Surface that a sector's records draw with, resolved to a row of the scene's when the sector is added.
pub(crate) enum StaticSurfaceDescriptor {
  /// Surface of the level, by its material.
  Level(StaticSectorSurface),
  Impostor(StaticSectorImpostorSurface),
}
