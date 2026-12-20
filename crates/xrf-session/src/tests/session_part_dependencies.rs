use std::sync::Arc;

use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::session_part::SessionPart;
use crate::session_part_id::SessionPartId;
use crate::session_parts::SessionParts;

/// A part read from nothing but files.
struct SourcePart;

impl SessionPart for SourcePart {
  type Value = Arc<u32>;

  const NAME: &'static str = "source";
}

/// A part whose build reads the source part, as it declares.
struct DerivedPart;

impl SessionPart for DerivedPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "derived";

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<SourcePart>()];
}

/// A part whose build reads the derived part, declaring nothing.
struct UndeclaredPart;

impl SessionPart for UndeclaredPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "undeclared";
}

/// A part that reads the derived part and the source part through it.
struct ComposedPart;

impl SessionPart for ComposedPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "composed";

  const DEPENDENCIES: &'static [SessionPartId] =
    &[SessionPartId::of::<DerivedPart>(), SessionPartId::of::<SourcePart>()];
}

/// What the reads below name: the derived part alone.
const READ_DEPENDENCIES: &[SessionPartId] = &[SessionPartId::of::<DerivedPart>()];

fn create_search() -> XraySearch {
  XraySearch::new(XrayVfs::new()).with_search_path("root", XrayLookupScope::all())
}

fn get_source(parts: &SessionParts, search: &XraySearch) -> Arc<u32> {
  parts.get_or_record::<SourcePart>(search, |_| Arc::new(1))
}

fn get_derived(parts: &SessionParts, search: &XraySearch) -> Arc<u32> {
  parts.get_or_record::<DerivedPart>(search, |search| Arc::new(*get_source(parts, search) + 1))
}

#[test]
fn lists_parts_with_what_they_depend_on_each_once_in_the_order_first_reached() {
  let listed: Vec<&str> =
    SessionPartId::list_transitive(&[SessionPartId::of::<ComposedPart>(), SessionPartId::of::<SourcePart>()])
      .into_iter()
      .map(SessionPartId::get_name)
      .collect();

  assert_eq!(listed, ["composed", "derived", "source"]);
}

#[test]
fn builds_a_part_that_reads_the_parts_it_names() {
  let parts: SessionParts = SessionParts::new();

  assert_eq!(*get_derived(&parts, &create_search()), 2);
  assert!(parts.is_held(SessionPartId::of::<SourcePart>()));
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "The part 'undeclared' reads the part 'derived' without naming it among its dependencies")]
fn panics_where_a_build_reads_a_part_it_does_not_name() {
  let parts: SessionParts = SessionParts::new();
  let search: XraySearch = create_search();

  parts.get_or_record::<UndeclaredPart>(&search, |search| get_derived(&parts, search));
}

#[test]
fn runs_a_declared_read_of_the_parts_it_names() {
  let parts: SessionParts = SessionParts::new();
  let read: u32 = parts.read_declared("read", READ_DEPENDENCIES, &create_search(), |search| {
    *get_derived(&parts, search)
  });

  assert_eq!(read, 2);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "The read 'read' reads the part 'source' without naming it among its dependencies")]
fn panics_where_a_declared_read_reads_a_part_it_does_not_name() {
  let parts: SessionParts = SessionParts::new();

  parts.read_declared("read", READ_DEPENDENCIES, &create_search(), |search| {
    get_source(&parts, search)
  });
}
