/// Surface of a part of a sector: its material, and the level's baked light on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StaticSectorSurface {
  /// Index of its material among the level's (`RenderLevelSource::get_materials`).
  pub material: u16,
  /// Lightmap of the sky's and the sun's share of light, for a surface lit with the scene.
  pub sky_visibility: Option<String>,
  /// Lightmap of baked light, for a surface blended over the lit scene.
  pub lightmap: Option<String>,
}
