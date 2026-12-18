use serde::{Deserialize, Serialize};
use xrf_item::ItemPlaceChange;
use xrf_math::Rect;

/// What a person changed of a sheet's slots and has not saved: where items lie, and which item a shared slot shows.
/// A pick names the item shown, so it follows the item wherever it is laid; no config holds one, so a sheet made again
/// without it chooses again.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSlotEdits {
  /// Items laid elsewhere than their configs lay them.
  pub places: Vec<ItemPlaceChange>,
  /// Items a person picked to be shown in the slot they lie in, one a slot at most.
  pub picks: Vec<String>,
}

impl EquipmentSlotEdits {
  /// The cells `section` lies in: where it is laid, else `read`, as its configs lay it.
  pub fn place_of(&self, section: &str, read: Rect<u32>) -> Rect<u32> {
    self
      .places
      .iter()
      .find(|change| change.section == section)
      .map_or(read, |change| change.place)
  }

  /// Whether `section` is picked to be shown in its slot.
  pub fn is_picked(&self, section: &str) -> bool {
    self.picks.iter().any(|picked| picked == section)
  }

  /// Whether both lay every item alike, whatever order they name them in.
  pub fn is_laid_as(&self, places: &[ItemPlaceChange]) -> bool {
    self.places.len() == places.len() && places.iter().all(|change| self.places.contains(change))
  }
}
