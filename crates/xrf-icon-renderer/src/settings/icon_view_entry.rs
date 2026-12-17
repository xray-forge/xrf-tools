use serde::Serialize;
use xrf_item::{ITEM_CATEGORIES, ItemCategory};

use crate::settings::IconView;

/// Icon view table row: how a kind of item is turned until one is given a view of its own.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IconViewEntry {
  pub category: ItemCategory,
  pub view: IconView,
}

impl IconViewEntry {
  /// Every category's view, in the order of [`ITEM_CATEGORIES`].
  pub fn list_all() -> Vec<Self> {
    ITEM_CATEGORIES
      .iter()
      .map(|entry| Self {
        category: entry.category,
        view: IconView::of_category(entry.category),
      })
      .collect()
  }
}
