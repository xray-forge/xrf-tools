use std::path::PathBuf;

use xrf_fs::StagingFaults;
use xrf_testing::GeneratedResources;

use crate::tests::sample;
use crate::{SaveCompression, SaveFile, SaveListing, SaveName, SaveRead, SaveSlot, SaveStore};

fn create_store(name: &str) -> SaveStore {
  SaveStore::new(GeneratedResources::create_dir(&format!("game-save/{name}")).expect("temporary directory"))
}

fn slot(slot: &str) -> SaveSlot {
  SaveSlot::new(slot).expect("slot")
}

fn name(name: &str) -> SaveName {
  SaveName::new(name).expect("name")
}

/// Writes a save named `name` in `slot`, written at `written_unix_ms`.
fn write_named(store: &SaveStore, slot: &SaveSlot, name: &str, written_unix_ms: u64) -> SaveFile {
  let mut file: SaveFile = sample::file(written_unix_ms, 2048);

  file.header.name = name.to_owned();
  store
    .write(slot, &file.encode(SaveCompression::DEFAULT).expect("encoded"))
    .expect("written");

  file
}

/// Writes a save named as its slot.
fn write(store: &SaveStore, slot: &SaveSlot, written_unix_ms: u64) -> SaveFile {
  write_named(store, slot, slot.as_str(), written_unix_ms)
}

#[test]
fn writes_a_save_and_reads_it_back_making_its_directory() {
  let store: SaveStore = create_store("round-trip");
  let store: SaveStore = SaveStore::new(store.get_directory().join("saves"));
  let name: SaveSlot = slot("before_the_bridge");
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
  let name: SaveSlot = slot("slot");
  let first: SaveFile = write(&store, &name, 10);
  let second: SaveFile = write(&store, &name, 20);

  assert_eq!(store.read(&name).expect("read").file, second);

  let path: PathBuf = store.get_path(&name);
  let mut damaged: Vec<u8> = xrf_fs::read(&path).expect("save");
  let last: usize = damaged.len() - 1;

  damaged[last] ^= 0xff;
  xrf_fs::write(&path, damaged).expect("damaged");

  let read: SaveRead = store.read(&name).expect("read");

  assert_eq!(read.file, first);
  assert!(read.backup_reason.expect("reason").contains("body is damaged"));
}

#[test]
fn refuses_a_damaged_save_without_a_backup_and_a_missing_one() {
  let store: SaveStore = create_store("damaged");
  let name: SaveSlot = slot("slot");

  assert!(
    store
      .read(&name)
      .expect_err("missing")
      .to_string()
      .contains("No save in slot 'slot'")
  );

  write(&store, &name, 10);
  xrf_fs::write(store.get_path(&name), b"XRFGS\r\n\x1a").expect("damaged");

  assert!(store.read(&name).is_err());
}

/// A deleted save is gone with its backup, not brought back from it.
#[test]
fn deletes_a_save_with_its_backup() {
  let store: SaveStore = create_store("delete");
  let name: SaveSlot = slot("slot");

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
  let name: SaveSlot = slot("slot");

  write(&store, &name, 10);

  let second: SaveFile = write(&store, &name, 20);
  let backup: Vec<u8> = xrf_fs::read(store.get_backup_path(&name)).expect("backup");
  let bytes: Vec<u8> = sample::file(30, 64).encode(SaveCompression::DEFAULT).expect("encoded");

  StagingFaults::fail_next_write();

  assert!(store.write(&name, &bytes).is_err());
  assert_eq!(store.read(&name).expect("read").file, second);
  assert_eq!(xrf_fs::read(store.get_backup_path(&name)).expect("backup"), backup);

  let leftovers: usize = xrf_fs::read_dir(store.get_directory()).expect("listed").count();

  assert_eq!(leftovers, 2, "the save and its backup, no staged file");
}

/// Saves list newest first, a save whose front does not read last; backups, staged files and other files never list.
#[test]
fn lists_saves_newest_first() {
  let store: SaveStore = create_store("list");

  write(&store, &slot("old"), 10);
  write(&store, &slot("new"), 30);
  write(&store, &slot("middle"), 20);
  write(&store, &slot("middle"), 25);
  xrf_fs::write(store.get_directory().join("broken.xrfgs"), b"no save").expect("broken");
  xrf_fs::write(store.get_directory().join("notes.txt"), b"notes").expect("notes");
  xrf_fs::write(store.get_directory().join(".hidden.xrfgs"), b"hidden").expect("hidden");

  let listings: Vec<SaveListing> = store.list().expect("listed");
  let names: Vec<&str> = listings.iter().map(SaveListing::get_name).collect();

  assert_eq!(names, ["new", "middle", "old", "broken"]);
  assert_eq!(listings[1].get_written_unix_ms(), Some(25));
  assert!(listings[3].summary.is_err());
}

/// Quick-saves read only their own fronts, in their order, skipping the ones not yet written.
#[test]
fn reads_the_listings_of_named_saves_alone() {
  let store: SaveStore = create_store("named");

  write(&store, &SaveSlot::quick(3), 30);
  write(&store, &SaveSlot::quick(1), 10);
  write(&store, &slot("manual"), 90);

  let listings: Vec<SaveListing> = store
    .read_listings(&[SaveSlot::quick(1), SaveSlot::quick(2), SaveSlot::quick(3)])
    .expect("listed");
  let read: Vec<(&str, Option<u64>)> = listings
    .iter()
    .map(|listing| (listing.slot.as_str(), listing.get_written_unix_ms()))
    .collect();

  assert_eq!(read, [("quicksave_1", Some(10)), ("quicksave_3", Some(30))]);
}

fn last_slot(store: &SaveStore) -> Option<String> {
  store
    .find_last()
    .expect("listed")
    .map(|listing| listing.slot.as_str().to_owned())
}

/// A load without a name reads the last save written that reads, quick or named, within one second too.
#[test]
fn finds_the_last_save_that_reads() {
  let store: SaveStore = create_store("last");

  assert_eq!(last_slot(&store), None);

  write(&store, &SaveSlot::quick(1), 1_700_000_000_300);
  write(&store, &slot("manual"), 1_700_000_000_900);
  write(&store, &SaveSlot::quick(2), 1_700_000_000_600);

  assert_eq!(last_slot(&store).as_deref(), Some("manual"));

  xrf_fs::write(store.get_path(&slot("manual")), b"no save").expect("damaged");

  assert_eq!(last_slot(&store).as_deref(), Some("quicksave_2"));
}

#[test]
fn lists_no_saves_without_a_directory() {
  let store: SaveStore = SaveStore::new(create_store("absent").get_directory().join("missing"));

  assert!(store.list().expect("listed").is_empty());
}

#[test]
fn refuses_a_slot_that_leaves_the_directory_or_hides() {
  for slot in ["", "..", "a/b", "a\\b", "c:", "NUL", ".quicksave", "trailing."] {
    assert!(SaveSlot::new(slot).is_err(), "{slot:?}");
  }

  assert_eq!(SaveSlot::quick(2).as_str(), "quicksave_2");
  assert!(SaveSlot::quick(2).is_quick());
  assert!(!slot("quicksave_").is_quick());
  assert!(!slot("quicksave_2_2").is_quick());
}

/// A name takes any text of a line, trimmed, and is the same name whatever its case.
#[test]
fn takes_any_name_of_a_line_and_matches_it_whatever_the_case() {
  for name in [
    "",
    "   ",
    "line\nbreak",
    "tab\there",
    &"x".repeat(SaveName::MAX_CHARS + 1),
  ] {
    assert!(SaveName::new(name).is_err(), "{name:?}");
  }

  let typed: SaveName = name("  Перед мостом: a/b?*  ");

  assert_eq!(typed.as_str(), "Перед мостом: a/b?*");
  assert!(typed.is_same("перед МОСТОМ: A/B?*"));
  assert!(name(&"é".repeat(SaveName::MAX_CHARS)).as_str().len() > SaveName::MAX_CHARS);
  assert_eq!(SaveName::quick(2).as_str(), "Quick save 2");
}

/// A slot made from a name is portable to every host: what no file system takes or tells apart by case is folded.
#[test]
fn makes_a_portable_slot_of_any_name() {
  for (typed, made) in [
    ("Before the Bridge", "before_the_bridge"),
    ("  a/b\\c:d?*e  ", "a_b_c_d_e"),
    ("--Shore--", "--shore--"),
    ("Перед мостом", "save"),
    ("Перед мостом 2", "2"),
    ("con", "save_con"),
    ("NUL", "save_nul"),
  ] {
    assert_eq!(SaveSlot::from_name(&name(typed)).as_str(), made, "{typed:?}");
  }

  assert_eq!(
    SaveSlot::from_name(&name(&"a".repeat(SaveName::MAX_CHARS)))
      .as_str()
      .len(),
    SaveSlot::MAX_LEN
  );
}

/// A save is found by its name whatever the case, else by its slot; a save under a name takes the slot of the one
/// named so, and a new name a slot of its own numbered apart from those taken and the quick-saves'.
#[test]
fn finds_a_save_by_its_name_and_gives_a_new_name_a_slot_of_its_own() {
  let store: SaveStore = create_store("by-name");

  write_named(&store, &slot("bridge"), "Bridge", 10);
  write_named(&store, &SaveSlot::quick(1), "Quick save 1", 20);
  write_named(&store, &slot("unnamed"), "", 30);

  let found = |typed: &str| -> Option<String> {
    store
      .find(&name(typed))
      .expect("listed")
      .map(|listing| listing.slot.as_str().to_owned())
  };

  assert_eq!(found("bRIDGE").as_deref(), Some("bridge"));
  assert_eq!(found("quick save 1").as_deref(), Some("quicksave_1"));
  assert_eq!(found("quicksave_1").as_deref(), Some("quicksave_1"));
  assert_eq!(found("unnamed").as_deref(), Some("unnamed"));
  assert_eq!(found("absent"), None);

  let slot_of = |typed: &str| -> String { store.find_slot(&name(typed)).expect("slot").as_str().to_owned() };

  assert_eq!(slot_of("BRIDGE"), "bridge");
  assert_eq!(slot_of("bridge?"), "bridge_2");
  assert_eq!(slot_of("Quicksave 1"), "quicksave_1_2");
  assert_eq!(slot_of("Fresh"), "fresh");

  // A deleted save's slot is free again, its backup gone with it.
  store.delete(&slot("bridge")).expect("deleted");

  assert_eq!(slot_of("Bridge?"), "bridge");
}
