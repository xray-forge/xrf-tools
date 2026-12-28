use xrf_renderer_core::StagedLane;

use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;

/// Records of one kind among a sector's staged ones (`StaticStagedRecords`).
#[derive(Clone, Debug)]
pub(crate) struct StaticStagedRun {
  pub kind: StaticRecordKind,
  pub records: StagedLane,
}
