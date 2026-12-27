use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::StaticSector;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Job state shared by the workers that pack a level's sectors: the source, the result channel, and the counts.
pub(crate) struct SectorPacking {
  pub source: Arc<dyn WorldLevelSource>,
  pub sender: Sender<SectorLoad>,
  pub total: u32,
  /// Sectors packed or skipped so far.
  pub finished: Arc<AtomicU32>,
}

impl SectorPacking {
  /// Submits every sector in `order` to `workers`; the last one to finish tells the source that packing finished.
  ///
  /// Releasing the level's handle drops the sectors not yet started, and the source is then never told.
  pub(crate) fn submit(&self, workers: &LoadWorkers, order: &[u32]) {
    for &sector in order {
      let total: u32 = self.total;
      let sender: Sender<SectorLoad> = self.sender.clone();
      let source: Arc<dyn WorldLevelSource> = Arc::clone(&self.source);
      let finished: Arc<AtomicU32> = Arc::clone(&self.finished);

      workers.submit(LoadPriority::Normal, move || {
        xrf_profiler::scope!("pack sector");

        let _ = sender.send(SectorLoad {
          sector,
          pack: Self::pack(source.as_ref(), sector),
        });

        // Each job counts itself after its sector, so the one that reaches the total runs after every sector was
        // packed.
        let is_last: bool = finished.fetch_add(1, Ordering::AcqRel) + 1 == total;

        if is_last {
          source.finish_packing();
        }
      });
    }
  }

  /// Packs one sector, converts its geometry and measures its surfaces.
  fn pack(source: &dyn WorldLevelSource, sector: u32) -> Result<PackedSector, String> {
    let pack: Result<PackedSector, String> = source
      .pack_sector(sector)
      .map(|package| PackedSector {
        tally: SurfaceTally::measure(&package),
        sector: StaticSector::from(package),
      })
      .map_err(|error| error.to_string());

    if let Err(error) = &pack {
      log::error!("Sector {sector} cannot be drawn: {error}");
    }

    pack
  }
}
