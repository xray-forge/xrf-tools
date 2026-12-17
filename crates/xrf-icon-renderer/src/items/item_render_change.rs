use serde::Deserialize;

use crate::settings::IconRenderConfig;

/// How an item's icon is to be drawn in place of how it was.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemRenderChange {
  /// The section declaring the item.
  pub section: String,
  /// As the configs said when it was read, which they have to say still for it to be changed.
  pub read: IconRenderConfig,
  pub render: IconRenderConfig,
}
