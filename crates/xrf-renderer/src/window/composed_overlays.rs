use xrf_renderer_features::OverlayParameters;
use xrf_renderer_scene::LevelOverlays;

/// Page overlays drawn over one viewport's picture, with the inputs of the overlay pass.
pub(crate) struct ComposedOverlays<'a> {
  pub parameters: OverlayParameters,
  pub overlays: &'a LevelOverlays,
}
