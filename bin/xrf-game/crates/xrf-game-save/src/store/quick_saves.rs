use crate::store::save_listing::SaveListing;
use crate::store::save_slot::SaveSlot;

/// Quick-saves rotate over a few numbered slots, `quicksave_1` and on, named `Quick save 1` and on: each quick-save
/// takes a missing one or else the oldest, so a quick-save made in a bad moment never costs the one before it. A
/// quick-load reads the last save of any kind ([`SaveStore::find_last`](crate::SaveStore::find_last)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickSaves {
  pub count: usize,
}

impl QuickSaves {
  pub const DEFAULT: Self = Self { count: 3 };

  /// The slots it rotates over, for [`SaveStore::read_listings`](crate::SaveStore::read_listings) to read alone rather
  /// than every save's front.
  pub fn get_slots(self) -> Vec<SaveSlot> {
    (1..=self.count.max(1)).map(SaveSlot::quick).collect()
  }

  /// The number of the quick-save the next one is written as, from `listings` holding at least the quick-saves: the
  /// first missing, else the one whose front does not read, else the oldest.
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
