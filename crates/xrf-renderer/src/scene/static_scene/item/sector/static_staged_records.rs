use xrf_error::XrfResult;
use xrf_renderer_core::{StagedLanes, StagingBuffer, StagingLane, UploadContext};

use crate::scene::static_scene::geometry::static_record_kind::StaticRecordKind;
use crate::scene::static_scene::geometry::static_record_run::StaticRecordRun;
use crate::scene::static_scene::item::sector::static_staged_run::StaticStagedRun;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;

/// A sector's records in staging buffers, already moved to their ranges, so the render thread only records copies.
pub(crate) struct StaticStagedRecords {
  pub pages: Vec<StagingBuffer>,
  pub runs: Vec<StaticStagedRun>,
}

impl StaticStagedRecords {
  /// Writes the records of `writer` into staging buffers from `uploads`.
  ///
  /// Safe on any thread, since it does not lock the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is out of memory or lost.
  pub(crate) fn stage(uploads: &UploadContext, writer: &StaticSceneWriter<'_>) -> XrfResult<Self> {
    let (kinds, records): (Vec<StaticRecordKind>, Vec<StagingLane<'_>>) = writer
      .list_records()
      .map(|StaticRecordRun { kind, records }| (kind, records))
      .unzip();
    let StagedLanes { pages, lanes } = uploads.stage_lanes("sector records", &records)?;

    Ok(Self {
      pages,
      runs: kinds
        .into_iter()
        .zip(lanes)
        .map(|(kind, records)| StaticStagedRun { kind, records })
        .collect(),
    })
  }
}
