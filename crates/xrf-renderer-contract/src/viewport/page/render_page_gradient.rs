use serde::{Deserialize, Serialize};

use crate::viewport::render_rect::RenderRect;

/// Linear gradient over a box of the page, as CSS `linear-gradient(angle, from, to)` paints it over a colour.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderPageGradient {
  /// Painted box, in device pixels of the window's client area.
  pub rect: RenderRect,
  /// Angle in degrees clockwise from pointing up, as in CSS.
  pub angle: f32,
  /// First and last colours, as sRGB channels and alpha from 0 to 1.
  pub from: [f32; 4],
  pub to: [f32; 4],
}
