use crate::alloc::staging_lane::StagingLane;
use crate::alloc::staging_page::StagingPage;

fn lay(lanes: &[StagingLane<'_>], most: u64) -> Vec<(u64, Vec<[u64; 4]>)> {
  StagingPage::lay(lanes, most)
    .into_iter()
    .map(|page| {
      let parts = page.parts.iter();

      (
        page.size,
        parts
          .map(|part| [part.lane as u64, part.offset, part.first, part.count])
          .collect(),
      )
    })
    .collect()
}

#[test]
fn splits_a_lane_between_elements_where_a_page_ends() {
  let triples: [[u32; 3]; 4] = [[0; 3]; 4];
  let words: [u32; 5] = [0; 5];
  let lanes: [StagingLane<'_>; 2] = [StagingLane::new(&triples), StagingLane::new(&words)];

  // Two of twelve bytes fit a page of 32, whose last eight no element fills.
  assert_eq!(
    lay(&lanes, 32),
    [
      (24, vec![[0, 0, 0, 2]]),
      (32, vec![[0, 0, 2, 2], [1, 24, 0, 2]]),
      (12, vec![[1, 0, 2, 3]]),
    ]
  );
}

#[test]
fn lays_no_page_for_empty_lanes() {
  let empty: [u32; 0] = [];

  assert!(lay(&[], 32).is_empty());
  assert!(lay(&[StagingLane::new(&empty)], 32).is_empty());
}

#[test]
fn gives_an_element_larger_than_a_page_one_of_its_own() {
  let words: [u32; 1] = [0];
  let large: [[u32; 10]; 2] = [[0; 10]; 2];

  assert_eq!(
    lay(&[StagingLane::new(&words), StagingLane::new(&large)], 32),
    [
      (4, vec![[0, 0, 0, 1]]),
      (40, vec![[1, 0, 0, 1]]),
      (40, vec![[1, 0, 1, 1]]),
    ]
  );
}
