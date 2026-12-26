use crate::store::save_listing::SaveListing;
use crate::store::save_slot::SaveSlot;

/// Rotation of quick-saves over a few slots, `quicksave_1` and on, named `Quick save 1` and on.
///
/// A quick-save takes a missing slot or else the oldest, so it never overwrites the one before it. A quick-load reads
/// the last save of any kind ([`SaveStore::find_last`](crate::SaveStore::find_last)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickSaves {
  pub count: usize,
}

impl QuickSaves {
  pub const DEFAULT: Self = Self { count: 3 };

  /// Returns the slots of the rotation, for [`SaveStore::read_listings`](crate::SaveStore::read_listings).
  pub fn get_slots(self) -> Vec<SaveSlot> {
    (1..=self.count.max(1)).map(SaveSlot::quick).collect()
  }

  /// Returns the number of the next quick-save: the first missing one, else one whose front does not read, else the
  /// oldest.
  ///
  /// `listings` must include every existing quick-save.
  pub fn find_next(self, listings: &[SaveListing]) -> usize {
    (1..=self.count.max(1))
      .min_by_key(|number| {
        let slot: SaveSlot = SaveSlot::quick(*number);

        listings
          .iter()
          .find(|listing| listing.slot == slot)
          .map(|listing| {
            listing
              .get_written_unix_ms()
              .map_or(1, |written| written.saturating_add(2))
          })
          .unwrap_or(0)
      })
      .unwrap_or(1)
  }
}

impl Default for QuickSaves {
  fn default() -> Self {
    Self::DEFAULT
  }
}
