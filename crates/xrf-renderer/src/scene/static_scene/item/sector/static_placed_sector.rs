use xrf_error::XrfResult;
use xrf_renderer_core::UploadContext;

use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;

/// Sector with its ranges allocated in the scene (`StaticScene::place_sector`), whose records are not written yet.
///
/// Its ranges are freed only by the scene, so it must come back through `StaticScene::add_sector`.
pub(crate) struct StaticPlacedSector {
  pub records: StaticSectorRecords,
  pub spans: StaticSpans,
  /// Row in the scene's surfaces of each surface its records name.
  pub surface_rows: Vec<u32>,
}

impl StaticPlacedSector {
  /// Moves the records to the sector's ranges and writes them into staging buffers from `uploads`. Call it once.
  ///
  /// Safe on any thread, since it does not lock the queue.
  ///
  /// # Errors
  ///
  /// Returns an error when the device is out of memory or lost.
  pub(crate) fn stage(&mut self, uploads: &UploadContext) -> XrfResult<StaticStagedRecords> {
    let writer: &mut StaticSceneWriter<'static> = &mut self.records.writer;

    writer.relocate_surfaces(&self.surface_rows);
    writer.relocate(&self.spans);

    for bounds in &mut self.records.streaming_bounds {
      bounds.surface = self.surface_rows[bounds.surface as usize];
    }

    StaticStagedRecords::stage(uploads, &self.records.writer)
  }
}
