use xrf_material::Material;

use crate::host::render_asset_source::RenderAssetSource;

/// Open level that a scene reads from while it draws.
///
/// Its content (sectors, lights, spawn, grass, particles, weather) is not read here; the host reads it and passes it to
/// the scene.
pub trait RenderLevelSource: RenderAssetSource {
  /// Returns the number of the level's sectors.
  fn get_sector_count(&self) -> u32;

  /// Returns the level's materials, which a sector's surface names by index (`StaticSectorSurface::material`).
  fn get_materials(&self) -> &[Material];
}
