use std::fs;
use std::path::PathBuf;

use xrf_fs::StagingFaults;
use xrf_testing::GeneratedResources;

use crate::tests::sample;
use crate::{SaveCompression, SaveFile, SaveListing, SaveName, SaveRead, SaveStore};

fn create_store(name: &str) -> SaveStore {
  SaveStore::new(GeneratedResources::create_dir(&format!("game-save/{name}")).expect("temporary directory"))
}

fn write(store: &SaveStore, name: &SaveName, written_unix_ms: u64) -> SaveFile {
  let file: SaveFile = sample::file(written_unix_ms, 2048);

  store
    .write(name, &file.encode(SaveCompression::DEFAULT).expect("encoded"))
    .expect("written");

  file
}

#[test]
fn writes_a_save_and_reads_it_back_making_its_directory() {
  let store: SaveStore = create_store("round-trip");
  let store: SaveStore = SaveStore::new(store.get_directory().join("saves"));
  let name: SaveName = SaveName::new("before the bridge").expect("name");
  let file: SaveFile = write(&store, &name, 10);
  let read: SaveRead = store.read(&name).expect("read");

  assert_eq!(read.file, file);
  assert_eq!(read.backup_reason, None);
  assert!(!store.get_backup_path(&name).exists(), "a first save keeps no backup");
  assert_eq!(store.read_summary(&name).expect("summary").header, file.header);
}

/// The second save under a name keeps the first as its backup, which stands in when the save is damaged.
#[test]
fn keeps_the_save_it_replaced_and_reads_it_when_the_save_is_damaged() {
  let store: SaveStore = create_store("backup");
  let name: SaveName = SaveName::new("slot").expect("name");
  let first: SaveFile = write(&store, &name, 10);
  let second: SaveFile = write(&store, &name, 20);

  assert_eq!(store.read(&name).expect("read").file, second);

  let path: PathBuf = store.get_path(&name);
  let mut damaged: Vec<u8> = fs::read(&path).expect("save");
  let last: usize = damaged.len() - 1;

  damaged[last] ^= 0xff;
  fs::write(&path, damaged).expect("damaged");

  let read: SaveRead = store.read(&name).expect("read");

  assert_eq!(read.file, first);
  assert!(read.backup_reason.expect("reason").contains("body is damaged"));
}

#[test]
fn refuses_a_damaged_save_without_a_backup_and_a_missing_one() {
  let store: SaveStore = create_store("damaged");
  let name: SaveName = SaveName::new("slot").expect("name");

  assert!(
    store
      .read(&name)
      .expect_err("missing")
      .to_string()
      .contains("No save 'slot'")
  );

  write(&store, &name, 10);
  fs::write(store.get_path(&name), b"XRFSAVE\x1a").expect("damaged");

  assert!(store.read(&name).is_err());
}

/// A deleted save is gone with its backup, not brought back from it.
#[test]
fn deletes_a_save_with_its_backup() {
  let store: SaveStore = create_store("delete");
  let name: SaveName = SaveName::new("slot").expect("name");

  write(&store, &name, 10);
  write(&store, &name, 20);
  store.delete(&name).expect("deleted");

  assert!(!store.get_path(&name).exists());
  assert!(!store.get_backup_path(&name).exists());
  assert!(store.read(&name).is_err());
}

/// A write that fails leaves the save that was there, and its backup, as they were.
#[test]
fn leaves_the_save_as_it_was_when_a_write_fails() {
  let store: SaveStore = create_store("failed-write");
  let name: SaveName = SaveName::new("slot").expect("name");

  write(&store, &name, 10);

  let second: SaveFile = write(&store, &name, 20);
  let backup: Vec<u8> = fs::read(store.get_backup_path(&name)).expect("backup");
  let bytes: Vec<u8> = sample::file(30, 64).encode(SaveCompression::DEFAULT).expect("encoded");

  StagingFaults::fail_next_write();

  assert!(store.write(&name, &bytes).is_err());
  assert_eq!(store.read(&name).expect("read").file, second);
  assert_eq!(fs::read(store.get_backup_path(&name)).expect("backup"), backup);

  let leftovers: usize = fs::read_dir(store.get_directory()).expect("listed").count();

  assert_eq!(leftovers, 2, "the save and its backup, no staged file");
}

/// Saves list newest first, a save whose front does not read last; backups, staged files and other files never list.
#[test]
fn lists_saves_newest_first() {
  let store: SaveStore = create_store("list");

  write(&store, &SaveName::new("old").expect("name"), 10);
  write(&store, &SaveName::new("new").expect("name"), 30);
  write(&store, &SaveName::new("middle").expect("name"), 20);
  write(&store, &SaveName::new("middle").expect("name"), 25);
  fs::write(store.get_directory().join("broken.xrfsave"), b"no save").expect("broken");
  fs::write(store.get_directory().join("notes.txt"), b"notes").expect("notes");
  fs::write(store.get_directory().join(".hidden.xrfsave"), b"hidden").expect("hidden");

  let listings: Vec<SaveListing> = store.list().expect("listed");
  let names: Vec<&str> = listings.iter().map(|listing| listing.name.as_str()).collect();

  assert_eq!(names, ["new", "middle", "old", "broken"]);
  assert_eq!(listings[1].get_written_unix_ms(), Some(25));
  assert!(listings[3].summary.is_err());
}

/// Quick-saves read only their own fronts, in their order, skipping the ones not yet written.
#[test]
fn reads_the_listings_of_named_saves_alone() {
  let store: SaveStore = create_store("named");

  write(&store, &SaveName::quick(3), 30);
  write(&store, &SaveName::quick(1), 10);
  write(&store, &SaveName::new("manual").expect("name"), 90);

  let listings: Vec<SaveListing> = store
    .read_listings(&[SaveName::quick(1), SaveName::quick(2), SaveName::quick(3)])
    .expect("listed");
  let read: Vec<(&str, Option<u64>)> = listings
    .iter()
    .map(|listing| (listing.name.as_str(), listing.get_written_unix_ms()))
    .collect();

  assert_eq!(read, [("quicksave_1", Some(10)), ("quicksave_3", Some(30))]);
}

/// A load without a name reads the last save written that reads, quick or named, within one second too.
#[test]
fn finds_the_last_save_that_reads() {
  let store: SaveStore = create_store("last");

  assert_eq!(store.find_last().expect("listed"), None);

  write(&store, &SaveName::quick(1), 1_700_000_000_300);
  write(&store, &SaveName::new("manual").expect("name"), 1_700_000_000_900);
  write(&store, &SaveName::quick(2), 1_700_000_000_600);

  assert_eq!(
    store.find_last().expect("listed"),
    Some(SaveName::new("manual").expect("name"))
  );

  fs::write(store.get_path(&SaveName::new("manual").expect("name")), b"no save").expect("damaged");

  assert_eq!(store.find_last().expect("listed"), Some(SaveName::quick(2)));
}

#[test]
fn lists_no_saves_without_a_directory() {
  let store: SaveStore = SaveStore::new(create_store("absent").get_directory().join("missing"));

  assert!(store.list().expect("listed").is_empty());
}

#[test]
fn refuses_a_name_that_leaves_the_directory_or_hides() {
  for name in ["", "..", "a/b", "a\\b", "c:", "NUL", ".quicksave", "trailing."] {
    assert!(SaveName::new(name).is_err(), "{name:?}");
  }

  assert_eq!(SaveName::quick(2).as_str(), "quicksave_2");
}
