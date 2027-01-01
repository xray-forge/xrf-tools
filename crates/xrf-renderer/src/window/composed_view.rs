use xrf_renderer_contract::RenderRect;
use xrf_renderer_features::{PresentParameters, ViewBinding};
use xrf_renderer_scene::HelperDraws;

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
