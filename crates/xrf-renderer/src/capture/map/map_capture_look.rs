use xrf_renderer_contract::{
  RenderBloomMode, RenderLighting, RenderScale, RenderShowFlags, RenderViewFeatures, RenderViewOptions,
};

use crate::capture::map::map_tile::MapTile;

/// Exposure adaptation speed of the metering view, fast enough to settle within its frames.
const METERING_ADAPTATION: f32 = 100.0;

/// Texels across the sun's single cascade, which spans a whole tile.
const SUN_CASCADE_RESOLUTION: u32 = 4096;

/// Options and lighting of a level map's tile: the viewport's, less anything that would differ between tiles.
///
/// `ViewLens` itself leaves out the effects that parallel rays cannot draw.
pub(crate) struct MapCaptureLook;

impl MapCaptureLook {
  /// Returns the options to draw `tile` with, based on the viewport's `options`.
  pub(crate) fn apply(options: &RenderViewOptions, tile: &MapTile) -> RenderViewOptions {
    let mut look: RenderViewOptions = options.clone();
    let show: &mut RenderShowFlags = &mut look.show;

    // Distance fog would grey low ground seen from above, and particles belong around a viewer the map has none of.
    show.is_fogged = false;
    show.is_particled = false;
    show.is_calibration_visible = false;

    let features: &mut RenderViewFeatures = &mut look.features;

    // Experimental: grass is planted over the whole tile at an even density.
    features.grass.is_enabled = tile.is_grassed;
    // Bloom reaches past a tile's margin and camera effects apply per tile, so either would leave seams.
    features.bloom.is_enabled = false;
    features.mip_chain_bloom.mode = RenderBloomMode::Separable;
    features.camera = features.camera.without_effects();
    features.shadows.resolution = SUN_CASCADE_RESOLUTION;

    look.output.upscaling.scale = RenderScale::Native;
    look.output.output_height = None;
    look.output.output_scale = 1.0;

    look
  }

  /// Returns the metering view's options: a tile's, with fast exposure adaptation.
  pub(crate) fn apply_metering(options: &RenderViewOptions, tile: &MapTile) -> RenderViewOptions {
    let mut look: RenderViewOptions = Self::apply(options, tile);

    look.features.exposure.adaptation = METERING_ADAPTATION;

    look
  }

  /// Returns the lighting of a tile, without rain, lightning or wind, which would leave seams between tiles.
  pub(crate) fn apply_lighting(lighting: &RenderLighting) -> RenderLighting {
    RenderLighting {
      rain: None,
      lightning_strike: None,
      tree_sway: None,
      ..lighting.clone()
    }
  }
}
