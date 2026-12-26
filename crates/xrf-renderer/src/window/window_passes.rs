use crate::feature::image::present::present_pass::PresentPass;
use crate::pass::window::backdrop_pass::BackdropPass;
use crate::pass::window::grid_pass::GridPass;
use crate::pass::window::overlay_pass::OverlayPass;
use crate::pass::window::ui_overlay_pass::UiOverlayPass;

/// Window composition passes at the window's format: backdrop, viewport pictures, overlays, the grid of empty
/// viewports, and the host UI overlay on top.
#[derive(Clone, Copy)]
pub(crate) struct WindowPasses<'a> {
  pub backdrop: &'a BackdropPass,
  pub present: &'a PresentPass,
  pub overlay: &'a OverlayPass,
  pub grid: &'a GridPass,
  pub ui_overlay: &'a UiOverlayPass,
}
