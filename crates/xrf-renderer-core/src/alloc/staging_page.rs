use crate::alloc::staging_lane::StagingLane;
use crate::alloc::staging_page_part::StagingPagePart;

/// Layout of one staging buffer shared by several lanes.
#[derive(Debug, Default)]
pub(super) struct StagingPage {
  /// Bytes laid so far.
  pub(super) size: u64,
  pub(super) parts: Vec<StagingPagePart>,
}

impl StagingPage {
  /// Lays `lanes` one after another in pages of at most `most` bytes, splitting a lane between elements where a page
  /// ends. Only a single element larger than that makes a larger page.
  pub(super) fn lay(lanes: &[StagingLane<'_>], most: u64) -> Vec<Self> {
    let mut pages: Vec<Self> = Vec::new();
    let mut page: Self = Self::default();

    for (index, lane) in lanes.iter().enumerate() {
      let total: u64 = lane.count();
      let mut first: u64 = 0;

      while first < total {
        // An element larger than a page gets one of its own.
        let least: u64 = u64::from(page.size == 0);
        let count: u64 = (total - first).min((most.saturating_sub(page.size) / lane.stride).max(least));

        if count == 0 {
          pages.push(std::mem::take(&mut page));

          continue;
        }

        page.parts.push(StagingPagePart {
          lane: index,
          offset: page.size,
          first,
          count,
        });
        page.size += count * lane.stride;
        first += count;
      }
    }

    if page.size > 0 {
      pages.push(page);
    }

    pages
  }
}
