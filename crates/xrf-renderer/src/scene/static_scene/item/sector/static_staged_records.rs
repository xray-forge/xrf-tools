use xrf_error::XrfResult;
use xrf_renderer_core::{StagingBuffer, UploadContext};

use crate::scene::static_scene::geometry::static_record_run::StaticRecordRun;
use crate::scene::static_scene::item::sector::static_staged_run::StaticStagedRun;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;

/// A sector's records in a staging buffer, already moved to their ranges, so the render thread only records copies.
pub(crate) struct StaticStagedRecords {
  pub staging: StagingBuffer,
  pub runs: Vec<StaticStagedRun>,
}

impl StaticStagedRecords {
  /// Writes the records of `writer` into a staging buffer from `uploads`, or returns `None` when it has none.
  ///
  /// Safe on any thread, since it does not lock the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is out of memory or lost.
  pub(crate) fn stage(uploads: &UploadContext, writer: &StaticSceneWriter<'_>) -> XrfResult<Option<Self>> {
    let records: Vec<StaticRecordRun<'_>> = writer.list_records().collect();
    let mut runs: Vec<StaticStagedRun> = Vec::with_capacity(records.len());
    let mut size: u64 = 0;

    for record in &records {
      runs.push(StaticStagedRun {
        kind: record.kind,
        offset: size,
      });
      size += record.bytes.len() as u64;
    }

    if size == 0 {
      return Ok(None);
    }

    let staging: StagingBuffer = uploads.stage("sector records", size, |mapped| {
      for (record, run) in records.iter().zip(&runs) {
        let first: usize = run.offset as usize;

        mapped
          .slice(first..first + record.bytes.len())
          .copy_from_slice(record.bytes);
      }
    })?;

    Ok(Some(Self { staging, runs }))
  }
}
