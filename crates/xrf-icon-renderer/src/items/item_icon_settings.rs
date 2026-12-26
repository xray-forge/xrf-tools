use serde::Serialize;
use xrf_item::Item;

use crate::settings::IconRenderConfig;

/// Item with the settings that draw its icon from a model.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemIconSettings {
  pub item: Item,
  /// Settings from the item's configs; equal to `standard` when they set nothing or keep the icon from being drawn.
  pub configured: IconRenderConfig,
  /// Settings of any item with the same category and model, including what the configs set for the category.
  pub standard: IconRenderConfig,
  /// Sections the item inherits its render from, nearest first; changing the render of one of them changes this item
  /// too. Empty when the item names its own render.
  pub follows: Vec<String>,
}
