use xrf_renderer_core::GraphTexture;

use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::weather::wet::puddles::level_surface_textures::LevelSurfaceTextures;

/// What the rain falls onto as the frame's graph holds it: the rain shadow map's depth, none where no cover is drawn,
/// and the level surface's water, lowest heights and puddles.
#[derive(Clone, Copy)]
pub(crate) struct RainShadowMaps {
  pub cover: Option<GraphTexture>,
  pub surface_water: GraphTexture,
  pub surface_lowest: GraphTexture,
  pub puddles: GraphTexture,
}

impl RainShadowMaps {
  /// What the shadows phase drew for the rain to fall onto.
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
