use serde::{Deserialize, Serialize};

use crate::viewport::page::render_page_gradient::RenderPageGradient;
use crate::viewport::page::render_page_plane::RenderPagePlane;

/// Background the page shows through transparent areas around its viewports.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPageBackdrop {
  /// Boxes from the outermost in, each painted over the ones before it; the first fills the window whatever its
  /// rectangle.
  pub planes: Vec<RenderPagePlane>,
  pub gradient: Option<RenderPageGradient>,
}
