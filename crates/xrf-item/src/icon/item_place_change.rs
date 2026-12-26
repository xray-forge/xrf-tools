use serde::{Deserialize, Serialize};
use xrf_math::Rect;

/// Move of one item on the inventory sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemPlaceChange {
  pub section: String,
  /// Cells as read, which the configs must still give.
  pub read: Rect<u32>,
  /// Cells to move to, of the same size.
  pub place: Rect<u32>,
}
