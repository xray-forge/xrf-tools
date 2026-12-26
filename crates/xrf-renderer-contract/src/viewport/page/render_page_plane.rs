use serde::{Deserialize, Serialize};

use crate::render_color::RenderColor;
use crate::viewport::render_rect::RenderRect;

/// Box of the page with a background under a viewport, which the renderer paints for it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPagePlane {
  /// Visible part of the box after clipping by its parents, in device pixels of the window's client area.
  pub rect: RenderRect,
  /// Corner radii in device pixels, in CSS order: top left, top right, bottom right, bottom left.
  pub radii: [f32; 4],
  pub color: RenderColor,
  /// Whether the page's gradient is painted over the colour.
  pub has_gradient: bool,
}
