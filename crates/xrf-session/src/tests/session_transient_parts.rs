//! A transient part kept while a reader naming it runs, released once the last ends, and built again for the next.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::session_part::SessionPart;
use crate::session_part_id::SessionPartId;
use crate::session_parts::SessionParts;

/// A large value other parts are derived from, kept only while they read it.
struct FormPart;

impl SessionPart for FormPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "form";

  const IS_TRANSIENT: bool = true;
}

/// A part derived from the form.
struct TracerPart;

impl SessionPart for TracerPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "tracer";

  const DEPENDENCIES: &'static [SessionPartId] = &[FORM];
}

const FORM: SessionPartId = SessionPartId::of::<FormPart>();

/// What a declared read of the form names.
const READ_DEPENDENCIES: &[SessionPartId] = &[FORM];

/// A store and how many times it built the form.
struct Store {
  parts: SessionParts,
  search: XraySearch,
  builds: AtomicU32,
}

impl Store {
  fn new() -> Self {
    Self {
      parts: SessionParts::new(),
      search: XraySearch::new(XrayVfs::new()).with_search_path("root", XrayLookupScope::all()),
      builds: AtomicU32::new(0),
    }
  }

  fn get_form(&self, search: &XraySearch) -> Arc<u32> {
    self.parts.get_or_record::<FormPart>(search, |_| {
      self.builds.fetch_add(1, Ordering::Relaxed);

      Arc::new(1)
    })
  }

  fn get_tracer(&self) -> Arc<u32> {
    self
      .parts
      .get_or_record::<TracerPart>(&self.search, |search| Arc::new(*self.get_form(search) + 1))
  }

  fn read_form<T>(&self, read: impl FnOnce(&XraySearch) -> T) -> T {
    self.parts.read_declared("read", READ_DEPENDENCIES, &self.search, read)
  }

  fn count_builds(&self) -> u32 {
    self.builds.load(Ordering::Relaxed)
  }
}

#[test]
fn releases_a_transient_part_once_the_build_reading_it_ends() {
  let store: Store = Store::new();

  assert_eq!(*store.get_tracer(), 2);
  assert!(store.parts.is_held(SessionPartId::of::<TracerPart>()));
  assert!(!store.parts.is_held(FORM));
  assert_eq!(store.parts.list_built(), ["form", "tracer"]);
}

#[test]
fn keeps_a_transient_part_while_another_reader_naming_it_runs() {
  let store: Store = Store::new();

  store.read_form(|search| {
    store.get_form(search);
    store.get_tracer();

    assert!(store.parts.is_held(FORM));
  });

  assert!(!store.parts.is_held(FORM));
  assert_eq!(store.count_builds(), 1);
}

#[test]
fn builds_a_released_transient_part_again_for_the_next_reader() {
  let store: Store = Store::new();

  store.read_form(|search| store.get_form(search));
  store.read_form(|search| store.get_form(search));

  assert_eq!(store.count_builds(), 2);
}

#[test]
fn keeps_a_transient_part_built_while_no_reader_runs_until_one_ends() {
  let store: Store = Store::new();

  store.get_form(&store.search);

  assert!(store.parts.is_held(FORM));

  store.get_tracer();

  assert!(!store.parts.is_held(FORM));
  assert_eq!(store.count_builds(), 1);
}
