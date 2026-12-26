use serde::Deserialize;

use crate::settings::IconRenderConfig;

/// New icon settings of an item, with the ones they replace.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemRenderChange {
  /// Section that declares the item.
  pub section: String,
  /// Settings the configs held when they were read; the change is refused when they hold others by now.
  pub read: IconRenderConfig,
  pub render: IconRenderConfig,
}
