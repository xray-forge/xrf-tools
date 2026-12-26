use xrf_renderer_core::GraphTexture;

use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::weather::wet::puddles::level_surface_textures::LevelSurfaceTextures;

/// Surfaces the rain falls onto, in the frame's graph: the rain shadow map's depth, `None` where no cover is drawn, and
/// the level surface's water, lowest heights and puddles.
#[derive(Clone, Copy)]
pub(crate) struct RainShadowMaps {
  pub cover: Option<GraphTexture>,
  pub surface_water: GraphTexture,
  pub surface_lowest: GraphTexture,
  pub puddles: GraphTexture,
}

impl RainShadowMaps {
  /// Returns the maps the shadows phase drew for the rain.
  pub(crate) fn of(shadowed: &ShadowsRecorded) -> Self {
    let LevelSurfaceTextures { lowest, puddles, water } = shadowed.surface;

    Self {
      cover: shadowed.covers.map(|covers| covers.depth),
      surface_water: water,
      surface_lowest: lowest,
      puddles,
    }
  }
}
