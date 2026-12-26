use serde::{Deserialize, Serialize};

use crate::viewport::page::render_page_backdrop::RenderPageBackdrop;
use crate::viewport::render_rect::RenderRect;

/// Place of a viewport in its window and the page's background around it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderViewportLayout {
  /// Rectangle of the viewport element, in device pixels of the window's client area.
  pub rect: RenderRect,
  /// Device pixels for each CSS pixel; input coordinates are in CSS pixels.
  pub scale: f32,
  /// Page background painted under the viewports, seen around them and where one lags behind a layout change.
  pub backdrop: RenderPageBackdrop,
}
