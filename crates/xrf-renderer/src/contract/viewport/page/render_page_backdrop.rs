use serde::{Deserialize, Serialize};

use crate::contract::viewport::page::render_page_gradient::RenderPageGradient;
use crate::contract::viewport::page::render_page_plane::RenderPagePlane;

/// What the page shows where it is transparent around its viewports: the boxes painting there, and the gradient laid
/// over some of them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPageBackdrop {
  /// Outermost first, each painted over the ones before it; the first fills the window whatever its box.
  pub planes: Vec<RenderPagePlane>,
  pub gradient: Option<RenderPageGradient>,
}
