use serde::{Deserialize, Serialize};
use xrf_math::Rect;

/// One item laid elsewhere on the inventory sheet: the cells its configs were read to give it, and those it is to have.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPlaceChange {
  pub section: String,
  /// Its cells as read, which the configs have to say still.
  pub read: Rect<u32>,
  /// Its cells from now on, as many as those read.
  pub place: Rect<u32>,
}
