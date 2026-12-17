use std::num::NonZeroU32;

use serde::Deserialize;
use xrf_icon_renderer::IconRenderConfig;

use crate::request::ItemRequest;

/// Which item to draw the icon of, and how.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemsDrawIconRequest {
  pub item: ItemRequest,
  pub render: IconRenderConfig,
  /// Pixels an inventory cell spans.
  pub density: NonZeroU32,
}
