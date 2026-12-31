use xrf_image::RgbaImage;
use xrf_world::WorldLevelFindings;

/// Drawn level map, with the weather that lit it and what is missing from it.
#[derive(Clone, Debug)]
pub struct LevelMapDrawing {
  /// Picture of the map, transparent where no geometry is.
  pub map: RgbaImage,
  /// Weather cycle that lit the map; `None` for the fixed noon of a game without cycles.
  pub weather: Option<String>,
  /// Parts of the level that could not be drawn.
  pub findings: WorldLevelFindings,
}
