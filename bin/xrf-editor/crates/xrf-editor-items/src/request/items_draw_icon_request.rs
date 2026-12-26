use std::num::NonZeroU32;

use serde::Deserialize;
use xrf_icon_renderer::IconRenderConfig;

use crate::request::ItemRequest;

/// Request to draw one item's icon with the given settings.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemsDrawIconRequest {
  pub item: ItemRequest,
  pub render: IconRenderConfig,
  /// Width and height of an inventory cell, in pixels.
  pub density: NonZeroU32,
}
