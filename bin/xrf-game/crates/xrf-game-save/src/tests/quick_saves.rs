use xrf_error::XrfError;

use crate::tests::sample;
use crate::{QuickSaves, SaveListing, SaveSlot, SaveSummary};

fn listing(slot: SaveSlot, written_unix_ms: Option<u64>) -> SaveListing {
  SaveListing {
    slot,
    summary: written_unix_ms
      .map(|written| SaveSummary {
        header: sample::file(written, 0).header,
        thumbnail: Vec::new(),
      })
      .ok_or_else(|| XrfError::invalid("damaged")),
  }
}

/// Quick-saves fill the missing numbers first, then one that does not read, then rotate over the oldest.
#[test]
fn takes_a_missing_quick_save_then_a_broken_one_then_the_oldest() {
  let quick: QuickSaves = QuickSaves::DEFAULT;

  assert_eq!(quick.find_next(&[]), 1);
  assert_eq!(quick.find_next(&[listing(SaveSlot::quick(1), Some(10))]), 2);

  let full: Vec<SaveListing> = vec![
    listing(SaveSlot::quick(1), Some(40)),
    listing(SaveSlot::quick(2), Some(20)),
    listing(SaveSlot::quick(3), Some(30)),
  ];

  assert_eq!(quick.find_next(&full), 2);

  let broken: Vec<SaveListing> = vec![
    listing(SaveSlot::quick(1), Some(40)),
    listing(SaveSlot::quick(2), Some(20)),
    listing(SaveSlot::quick(3), None),
  ];

  assert_eq!(quick.find_next(&broken), 3);
}

/// Quick-saves made within one second, as a held quick-save key makes them, stay ordered: the next save takes the
/// oldest, though the last wrapped around to the first number.
#[test]
fn orders_quick_saves_made_within_one_second() {
  let quick: QuickSaves = QuickSaves::DEFAULT;
  let listings: Vec<SaveListing> = vec![
    listing(SaveSlot::quick(1), Some(1_700_000_000_900)),
    listing(SaveSlot::quick(2), Some(1_700_000_000_300)),
    listing(SaveSlot::quick(3), Some(1_700_000_000_600)),
  ];

  assert_eq!(quick.find_next(&listings), 2);
}
