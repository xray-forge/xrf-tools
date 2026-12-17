use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayInputRecord, XrayLookupScope, XraySearch, XrayVfs};

use crate::session_carried_parts::SessionCarriedParts;
use crate::session_part::SessionPart;
use crate::session_parts::SessionParts;

/// A part filled a key at a time after its build.
struct KeyedPart;

impl SessionPart for KeyedPart {
  type Value = Arc<Mutex<Vec<&'static str>>>;

  const NAME: &'static str = "keyed";

  const IS_POOLED: bool = false;

  fn to_detached(value: &Self::Value) -> Self::Value {
    Arc::new(Mutex::new(value.lock().unwrap().clone()))
  }
}

/// A part whole once built.
struct WholePart;

impl SessionPart for WholePart {
  type Value = Arc<u32>;

  const NAME: &'static str = "whole";
}

/// The file the whole part is read from here.
const SOURCE: &str = "levels\\source.bin";

/// Files where the whole part's source is absent, as a search over them.
fn create_search() -> XraySearch {
  XraySearch::new(XrayVfs::new()).with_search_path("root", XrayLookupScope::all())
}

/// Files where the whole part's source came since.
fn create_changed_vfs() -> XrayVfs {
  let root: PathBuf =
    GeneratedTree::fill_with("session_parts/released", &["levels/source.bin"], "payload").expect("the tree is written");
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("the tree mounts");

  vfs
}

/// Asks for the whole part, built as `value` from its source.
fn get_whole(parts: &SessionParts, search: &XraySearch, value: u32) -> Arc<u32> {
  parts.get_or_record::<WholePart>(search, |search| {
    search.find(SOURCE).expect("the lookup succeeds");

    Arc::new(value)
  })
}

#[test]
fn a_carried_part_keeps_what_was_read_and_nothing_its_old_readers_add() {
  let parts: SessionParts = SessionParts::new();
  let keys: Arc<Mutex<Vec<&'static str>>> = parts.get_or_init::<KeyedPart>(Arc::default);
  let whole: Arc<u32> = parts.get_or_init::<WholePart>(|| Arc::new(1));

  keys.lock().unwrap().push("before");

  let SessionCarriedParts { parts: next, stale } = parts.to_current(&XrayVfs::new());

  // A reader still on the old snapshot reads on into its part.
  keys.lock().unwrap().push("after");

  let carried: Arc<Mutex<Vec<&'static str>>> = next.get::<KeyedPart>().expect("the part is carried");

  assert!(stale.is_empty());
  assert_eq!(*carried.lock().unwrap(), ["before"]);
  assert!(
    Arc::ptr_eq(&whole, &next.get::<WholePart>().expect("the part is carried")),
    "a part whole once built is shared"
  );
}

#[test]
fn a_released_part_drops_its_value_and_counts_as_built_until_asked_for_again() {
  let parts: SessionParts = SessionParts::new();
  let search: XraySearch = create_search();
  let held: Arc<u32> = get_whole(&parts, &search, 1);

  parts.release::<WholePart>();

  assert_eq!(Arc::strong_count(&held), 1, "the reader holds the only value left");
  assert!(parts.get::<WholePart>().is_none());
  assert_eq!(parts.list_built(), ["whole"]);

  assert_eq!(*get_whole(&parts, &search, 2), 2, "it is built again");
  assert_eq!(*get_whole(&parts, &search, 3), 2, "and kept as any part");
  assert_eq!(parts.get::<WholePart>().as_deref(), Some(&2));

  parts.release::<WholePart>();

  assert!(parts.get::<WholePart>().is_none(), "it is released as any part");
}

#[test]
fn a_released_part_is_carried_with_its_inputs_and_goes_stale_with_them() {
  let parts: SessionParts = SessionParts::new();
  let search: XraySearch = create_search();

  get_whole(&parts, &search, 1);
  parts.release::<WholePart>();

  // Carried twice, so what the carried part keeps of its inputs is checked too.
  let SessionCarriedParts { parts: next, stale } = parts.to_current(search.get_vfs());

  assert!(stale.is_empty());
  assert!(next.get::<WholePart>().is_none());
  assert_eq!(next.list_built(), ["whole"]);

  let SessionCarriedParts { parts: next, stale } = next.to_current(&create_changed_vfs());

  assert_eq!(stale, ["whole"]);
  assert!(next.list_built().is_empty());
}

#[test]
fn a_released_part_is_carried_while_it_is_built_again() {
  let parts: SessionParts = SessionParts::new();
  let search: XraySearch = create_search();

  get_whole(&parts, &search, 1);
  parts.release::<WholePart>();

  let rebuilt: Arc<u32> = parts.get_or_record::<WholePart>(&search, |_| {
    let SessionCarriedParts { parts: next, stale } = parts.to_current(search.get_vfs());

    assert!(stale.is_empty());
    assert_eq!(next.list_built(), ["whole"]);

    Arc::new(2)
  });

  assert_eq!(*rebuilt, 2);
}

#[test]
fn releasing_leaves_a_part_not_built_alone() {
  let parts: SessionParts = SessionParts::new();

  parts.release::<WholePart>();

  assert!(parts.list_built().is_empty(), "a part never requested");

  let built: Arc<u32> = parts.get_or_init::<WholePart>(|| {
    parts.release::<WholePart>();

    assert!(parts.list_built().is_empty(), "a part still building");

    Arc::new(1)
  });

  assert!(
    Arc::ptr_eq(&built, &parts.get::<WholePart>().expect("the part is kept")),
    "the build lands where it was asked for"
  );
}

#[test]
fn a_released_part_kept_from_an_opening_is_built_again() {
  let parts: SessionParts = SessionParts::new().with::<WholePart>(Arc::new(1), XrayInputRecord::new());

  parts.release::<WholePart>();

  assert_eq!(parts.list_built(), ["whole"]);
  assert_eq!(*parts.get_or_init::<WholePart>(|| Arc::new(2)), 2);
}
