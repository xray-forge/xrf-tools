use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::StaticSector;
use xrf_streaming::{LoadPriority, LoadWorkers};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// What packs a level's sectors on the workers and hands each to its loader as it is done: the source, the channel,
/// how many there are and how many finished, and whether the loader let them go.
pub(crate) struct SectorPacking {
  pub source: Arc<dyn WorldLevelSource>,
  pub sender: Sender<SectorLoad>,
  pub total: u32,
  /// How many sectors were packed or skipped.
  pub finished: Arc<AtomicU32>,
  pub is_cancelled: Arc<AtomicBool>,
}

impl SectorPacking {
  /// Submits every sector in `order` to `workers`, none where the loader already let them go. The last to finish tells
  /// the source that packing finished, unless the loader let them go.
  pub(crate) fn submit(&self, workers: &LoadWorkers, order: &[u32]) {
    if self.is_cancelled.load(Ordering::Acquire) {
      return;
    }

    for &sector in order {
      let total: u32 = self.total;
      let sender: Sender<SectorLoad> = self.sender.clone();
      let source: Arc<dyn WorldLevelSource> = Arc::clone(&self.source);
      let is_cancelled: Arc<AtomicBool> = Arc::clone(&self.is_cancelled);
      let finished: Arc<AtomicU32> = Arc::clone(&self.finished);

      workers.submit(LoadPriority::Normal, move || {
        if !is_cancelled.load(Ordering::Acquire) {
          let _ = sender.send(SectorLoad {
            sector,
            pack: Self::pack(source.as_ref(), sector),
          });
        }

        // Each job counts itself after its sector, so the one reaching the total ends after every sector was packed.
        let is_last: bool = finished.fetch_add(1, Ordering::AcqRel) + 1 == total;

        if is_last && !is_cancelled.load(Ordering::Acquire) {
          source.finish_packing();
        }
      });
    }
  }

  /// One sector packed and its geometry converted, with what its surfaces draw.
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
