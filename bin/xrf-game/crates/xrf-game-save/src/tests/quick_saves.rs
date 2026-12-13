use xrf_error::XrfError;

use crate::tests::sample;
use crate::{QuickSaves, SaveListing, SaveName, SaveSummary};

fn listing(name: SaveName, written_unix_ms: Option<u64>) -> SaveListing {
  SaveListing {
    name,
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

  assert_eq!(quick.find_next(&[]), SaveName::quick(1));
  assert_eq!(
    quick.find_next(&[listing(SaveName::quick(1), Some(10))]),
    SaveName::quick(2)
  );

  let full: Vec<SaveListing> = vec![
    listing(SaveName::quick(1), Some(40)),
    listing(SaveName::quick(2), Some(20)),
    listing(SaveName::quick(3), Some(30)),
  ];

  assert_eq!(quick.find_next(&full), SaveName::quick(2));

  let broken: Vec<SaveListing> = vec![
    listing(SaveName::quick(1), Some(40)),
    listing(SaveName::quick(2), Some(20)),
    listing(SaveName::quick(3), None),
  ];

  assert_eq!(quick.find_next(&broken), SaveName::quick(3));
}

/// A quick-load reads the newest quick-save that reads, never another save.
#[test]
fn loads_the_newest_quick_save() {
  let quick: QuickSaves = QuickSaves::DEFAULT;
  let listings: Vec<SaveListing> = vec![
    listing(SaveName::new("manual").expect("name"), Some(90)),
    listing(SaveName::quick(4), Some(80)),
    listing(SaveName::quick(1), Some(40)),
    listing(SaveName::quick(2), None),
    listing(SaveName::quick(3), Some(50)),
  ];

  assert_eq!(quick.find_newest(&listings), Some(SaveName::quick(3)));
  assert_eq!(quick.find_newest(&[]), None);
}

/// Quick-saves made within one second, as a held quick-save key makes them, stay ordered: the load reads the last
/// written, though it wrapped around to the first number, and the next save takes the oldest.
#[test]
fn orders_quick_saves_made_within_one_second() {
  let quick: QuickSaves = QuickSaves::DEFAULT;
  let listings: Vec<SaveListing> = vec![
    listing(SaveName::quick(1), Some(1_700_000_000_900)),
    listing(SaveName::quick(2), Some(1_700_000_000_300)),
    listing(SaveName::quick(3), Some(1_700_000_000_600)),
  ];

  assert_eq!(quick.find_newest(&listings), Some(SaveName::quick(1)));
  assert_eq!(quick.find_next(&listings), SaveName::quick(2));
}
