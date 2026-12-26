use xrf_renderer_contract::RenderRect;

use crate::feature::image::present::present_parameters::PresentParameters;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::page::helpers::view::helper_draws::HelperDraws;
use crate::window::composed_overlays::ComposedOverlays;

/// One viewport's content in a window composition: its camera, its picture (`None` draws its grid), its overlays and
/// helpers, its whole rectangle, and the visible part of it.
pub(crate) struct ComposedView<'a> {
  pub binding: &'a ViewBinding,
  pub present: Option<PresentParameters<'a>>,
  pub overlays: Option<ComposedOverlays<'a>>,
  pub helpers: HelperDraws<'a>,
  pub rect: RenderRect,
  pub shown: RenderRect,
}
