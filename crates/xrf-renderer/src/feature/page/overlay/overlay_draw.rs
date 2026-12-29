use crate::feature::page::overlay::overlay_parameters::OverlayParameters;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::scene::level::page::level_overlays::LevelOverlays;

/// Inputs of one overlay draw over a view's frame: its camera and frame parameters, the page's overlays, absent for a
/// screenshot, then the helpers' wires and icons.
pub(crate) struct OverlayDraw<'a> {
  pub view: &'a ViewBinding,
  pub parameters: &'a OverlayParameters,
  pub overlays: Option<&'a LevelOverlays>,
  pub helpers: HelperDraws<'a>,
}
