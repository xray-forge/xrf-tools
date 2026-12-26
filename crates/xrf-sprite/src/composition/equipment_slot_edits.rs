use serde::{Deserialize, Serialize};
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;

use crate::composition::EquipmentSheetSize;

/// Unsaved changes to a sheet's layout: item places, the item each shared slot shows, and the sheet's size.
///
/// A pick names an item, so it follows the item. No config stores picks, so a sheet composed without them chooses
/// again.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSlotEdits {
  /// Items moved from the cells their configs give them.
  pub places: Vec<ItemPlaceChange>,
  /// Sections of items picked to be shown in their slots, at most one per slot.
  pub picks: Vec<String>,
  /// New size of the sheet, or `None` to keep its own.
  pub size: Option<EquipmentSheetSize>,
}

impl EquipmentSlotEdits {
  /// Returns the cells `section` is moved to, or `read`, the cells its configs give it.
  pub fn place_of(&self, section: &str, read: Rect<u32>) -> Rect<u32> {
    self
      .places
      .iter()
      .find(|change| change.section == section)
      .map_or(read, |change| change.place)
  }

  /// Returns whether `section` is picked to be shown in its slot.
  pub fn is_picked(&self, section: &str) -> bool {
    self.picks.iter().any(|picked| picked == section)
  }

  /// Returns whether both make the same moves, in any order, on a sheet of the same size; picks are ignored.
  pub fn is_laid_as(&self, other: &Self) -> bool {
    self.size == other.size
      && self.places.len() == other.places.len()
      && other.places.iter().all(|change| self.places.contains(change))
  }
}
