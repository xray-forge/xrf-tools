use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;

/// Records of one kind in a sector's staging buffer (`StaticStagedRecords`), from byte `offset`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticStagedRun {
  pub kind: StaticRecordKind,
  pub offset: u64,
}
