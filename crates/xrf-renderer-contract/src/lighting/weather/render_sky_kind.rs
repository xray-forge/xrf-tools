use crate::lighting::weather::render_sky_cubes::RenderSkyCubes;

/// Source of a sky's light along a direction.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderSkyKind {
  /// Painted or photographed skies, read from cube textures.
  Cubes(RenderSkyCubes),
}

impl Default for RenderSkyKind {
  fn default() -> Self {
    Self::Cubes(RenderSkyCubes::default())
  }
}
