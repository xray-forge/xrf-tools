/// Part of a lane laid in a page: `count` elements of lane `lane` from element `first`, at byte `offset`.
#[derive(Clone, Copy, Debug)]
pub(super) struct StagingPagePart {
  pub(super) lane: usize,
  pub(super) offset: u64,
  pub(super) first: u64,
  pub(super) count: u64,
}
