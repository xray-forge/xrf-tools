use serde::Serialize;
use xrf_item::Item;

use crate::settings::IconRenderConfig;

/// An item and how its icon is drawn from a model.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemIconSettings {
  pub item: Item,
  /// As its configs say; the standard where they say nothing, or keep it from being drawn.
  pub configured: IconRenderConfig,
  /// As any item of its category and model is drawn unless its own configs say otherwise, what the configs say of its
  /// category included.
  pub standard: IconRenderConfig,
  /// The sections it is drawn as while its own says nothing of that, the first to say anything deciding: giving one of
  /// them another render gives it to this item too. None where it says it itself.
  pub follows: Vec<String>,
}
