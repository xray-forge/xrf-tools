use crate::feature::image::present::present_pass::PresentPass;
use crate::pass::window::backdrop_pass::BackdropPass;
use crate::pass::window::grid_pass::GridPass;
use crate::pass::window::layer_pass::LayerPass;
use crate::pass::window::overlay_pass::OverlayPass;

/// Window composition passes at the window format: backdrop, viewport pictures, overlays, grid for empty viewports, and
/// the host layer on top.
#[derive(Clone, Copy)]
pub(crate) struct WindowPasses<'a> {
  pub backdrop: &'a BackdropPass,
  pub present: &'a PresentPass,
  pub overlay: &'a OverlayPass,
  pub grid: &'a GridPass,
  pub layer: &'a LayerPass,
}
