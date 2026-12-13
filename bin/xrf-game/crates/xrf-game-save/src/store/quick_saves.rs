use crate::store::save_listing::SaveListing;
use crate::store::save_name::SaveName;

/// Quick-saves rotate over a few numbered saves, `quicksave_1` and on: each quick-save takes a missing one or else the
/// oldest, and a quick-load reads the newest, so a quick-save made in a bad moment never costs the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickSaves {
  pub count: usize,
}

impl QuickSaves {
  pub const DEFAULT: Self = Self { count: 3 };

  /// The names it rotates over, for [`SaveStore::read_listings`](crate::SaveStore::read_listings) to read alone rather
  /// than every save's front.
  pub fn get_names(self) -> Vec<SaveName> {
    (1..=self.count.max(1)).map(SaveName::quick).collect()
  }

  /// The quick-save the next one is written as, from `listings` holding at least the quick-saves: the first missing,
  /// else the one whose front does not read, else the oldest.
  pub fn find_next(self, listings: &[SaveListing]) -> SaveName {
    self
      .get_names()
      .into_iter()
      .min_by_key(|name| {
        listings
          .iter()
          .find(|listing| listing.name == *name)
          .map(|listing| {
            listing
              .get_written_unix_ms()
              .map_or(1, |written| written.saturating_add(2))
          })
          .unwrap_or(0)
      })
      .unwrap_or_else(|| SaveName::quick(1))
  }

  /// The quick-save a quick-load reads, from `listings` holding at least the quick-saves: the newest that reads.
  pub fn find_newest(self, listings: &[SaveListing]) -> Option<SaveName> {
    let names: Vec<SaveName> = self.get_names();

    listings
      .iter()
      .filter(|listing| names.contains(&listing.name))
      .filter_map(|listing| listing.get_written_unix_ms().map(|written| (written, &listing.name)))
      .max_by_key(|(written, _)| *written)
      .map(|(_, name)| name.clone())
  }
}

impl Default for QuickSaves {
  fn default() -> Self {
    Self::DEFAULT
  }
}
