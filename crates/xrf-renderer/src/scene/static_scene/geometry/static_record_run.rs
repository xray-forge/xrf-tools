use bytemuck::NoUninit;
use xrf_renderer_core::StagingLane;

use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;

/// Records of one kind that a scene item writes, one for each element of its range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticRecordRun<'a> {
  pub kind: StaticRecordKind,
  pub records: StagingLane<'a>,
}

impl<'a> StaticRecordRun<'a> {
  pub(crate) fn new<T: NoUninit>(kind: StaticRecordKind, records: &'a [T]) -> Self {
    Self {
      kind,
      records: StagingLane::new(records),
    }
  }
}
