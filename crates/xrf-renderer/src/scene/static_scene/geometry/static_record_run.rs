use bytemuck::NoUninit;

use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;

/// Records of one kind that a scene item writes, as the bytes of its whole range.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticRecordRun<'a> {
  pub kind: StaticRecordKind,
  pub bytes: &'a [u8],
}

impl<'a> StaticRecordRun<'a> {
  pub(crate) fn new<T: NoUninit>(kind: StaticRecordKind, records: &'a [T]) -> Self {
    Self {
      kind,
      bytes: bytemuck::cast_slice(records),
    }
  }
}
