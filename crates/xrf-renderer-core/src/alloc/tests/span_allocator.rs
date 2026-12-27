use xrf_collections::BTreeSet;

use crate::alloc::{Span, SpanAllocator};

#[test]
fn reuses_a_freed_range() {
  let mut allocator: SpanAllocator = SpanAllocator::new(1024);
  let first: Span = allocator.allocate(100).unwrap();
  let offset: u32 = first.get_offset();

  allocator.free(first);

  assert_eq!(allocator.allocate(100).unwrap().get_offset(), offset);
}

#[test]
fn refuses_what_no_region_has_room_for() {
  let mut allocator: SpanAllocator = SpanAllocator::new(64);

  assert!(allocator.allocate(65).is_none());
  assert!(allocator.allocate(64).is_some());
  assert!(allocator.allocate(1).is_none());
}

#[test]
fn grows_into_a_new_region_keeping_held_offsets() {
  let mut allocator: SpanAllocator = SpanAllocator::new(64);
  let held: Span = allocator.allocate(64).unwrap();
  let capacity: u32 = allocator.get_grown_capacity(100);

  assert_eq!(capacity, 264);

  allocator.grow(capacity);

  let added: Span = allocator.allocate(100).unwrap();

  assert_eq!(held.get_offset(), 0);
  assert!(added.get_offset() >= 64, "the new range lies in the new region");
  assert_eq!(allocator.get_capacity(), 264);

  allocator.free(held);

  assert_eq!(
    allocator.allocate(64).unwrap().get_offset(),
    0,
    "a freed range of the first region is reused"
  );
}

#[test]
fn grows_at_least_double() {
  let allocator: SpanAllocator = SpanAllocator::new(1000);

  assert_eq!(allocator.get_grown_capacity(1), 2000);
}

#[test]
fn hands_out_every_element_of_a_small_region_as_a_span_of_its_own() {
  for capacity in [1, 2, 3, 1024] {
    let mut allocator: SpanAllocator = SpanAllocator::new(capacity);
    let offsets: BTreeSet<u32> = (0..capacity)
      .map(|_| allocator.allocate(1).expect("an element is free").get_offset())
      .collect();

    assert_eq!(offsets, (0..capacity).collect::<BTreeSet<u32>>());
    assert!(allocator.allocate(1).is_none());
  }
}

#[test]
fn holds_the_spans_a_region_promises_with_a_free_range_beside_each() {
  let mut allocator: SpanAllocator = SpanAllocator::new(1 << 20);
  let spans: Vec<Span> = (1..SpanAllocator::REGION_SPANS * 2)
    .map(|_| allocator.allocate(1).expect("a table of room for them"))
    .collect();
  let mut held: Vec<Span> = Vec::new();

  // Freeing every other span leaves free ranges too short for a span of two, each a node of the table.
  for (index, span) in spans.into_iter().enumerate() {
    if index % 2 == 0 {
      allocator.free(span);
    } else {
      held.push(span);
    }
  }

  held.push(allocator.allocate(2).expect("the last of the promised spans"));

  assert_eq!(held.len() as u32, SpanAllocator::REGION_SPANS);
}

#[test]
fn refuses_past_what_a_region_tracks_until_it_grows() {
  let mut allocator: SpanAllocator = SpanAllocator::new(1 << 20);
  let mut spans: Vec<Span> = std::iter::from_fn(|| allocator.allocate(1)).collect();

  assert!(spans.len() as u32 >= SpanAllocator::REGION_SPANS);
  assert!((spans.len() as u32) < allocator.get_capacity(), "elements were left");

  let capacity: u32 = allocator.get_grown_capacity(1);

  allocator.grow(capacity);

  assert!(
    allocator.allocate(1).expect("the new region has room").get_offset() >= 1 << 20,
    "the new range lies in the new region"
  );

  let freed: Span = spans.pop().expect("a span held");
  let offset: u32 = freed.get_offset();

  allocator.free(freed);

  assert_eq!(
    allocator.allocate(1).expect("a span was freed").get_offset(),
    offset,
    "the full region takes a span again once one is freed"
  );
}

#[test]
fn a_region_grown_for_a_request_holds_it() {
  for count in [1, 2, 3, 17, 1000, 65_537, 1_000_003] {
    let mut allocator: SpanAllocator = SpanAllocator::new(1);

    assert!(allocator.allocate(1).is_some());

    let capacity: u32 = allocator.get_grown_capacity(count);

    allocator.grow(capacity);

    assert!(allocator.allocate(count).is_some(), "{count} elements");
  }
}

// The last span finds exactly the room reserved for it, which its size bin must not be rounded past.
#[test]
fn a_reserved_region_holds_its_count_in_spans_of_any_sizes_and_order() {
  for sizes in [
    vec![2_156_312],
    vec![1, 65_537, 1_000_003],
    vec![1_000_003, 65_537, 1],
    vec![17; 1000],
    vec![5, 5, 5, 5],
    vec![1],
  ] {
    let mut allocator: SpanAllocator = SpanAllocator::new(1);

    assert!(allocator.allocate(1).is_some());

    let count: u32 = sizes.iter().sum();
    let capacity: u32 = allocator.get_reserved_capacity(count);

    allocator.grow(capacity);

    assert!(capacity <= 1 + count + count / 8);

    for size in &sizes {
      assert!(allocator.allocate(*size).is_some(), "{size} of {sizes:?}");
    }
  }
}
