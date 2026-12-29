use crate::feature::page::overlay::overlay_parameters::OverlayParameters;
use crate::scene::level::page::level_overlays::LevelOverlays;

/// Page overlays drawn over one viewport's picture, with the inputs of the overlay pass.
pub(crate) struct ComposedOverlays<'a> {
  pub parameters: OverlayParameters,
  pub overlays: &'a LevelOverlays,
}
