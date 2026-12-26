use xrf_material::XraySurfaceDescriptor;

use crate::host::render_asset_source::RenderAssetSource;

/// Open level that a scene reads from while it draws.
///
/// Its content (sectors, lights, spawn, grass, particles, weather) is not read here; the host reads it and passes it to
/// the scene.
pub trait RenderLevelSource: RenderAssetSource {
  /// Returns the number of the level's sectors.
  fn get_sector_count(&self) -> u32;

  /// Returns the surface of each entry in the level's shader table, indexed by the shader id of a sector's surface.
  fn get_surfaces(&self) -> &[XraySurfaceDescriptor];
}
