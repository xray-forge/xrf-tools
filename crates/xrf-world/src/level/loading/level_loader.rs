use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::{LoadPriority, LoaderReceiver, RenderWorkers, StaticSector};
use xrf_visual::SectorMeasure;

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_intake::SectorIntake;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Packs a level's sectors side by side on the loader threads, every one submitted at once and the largest first, the
/// workers' one bound holding them with every other load (`RenderWorkers::submit`), and hands each to the render thread
/// as it is done. It first measures every sector from the level's headers (`WorldLevelSource::measure_sectors`),
/// packing nothing and handing nothing over until those measures are in: they order the packing, so the largest sector
/// is not left to end the load, and size the scene's geometry before the first sector lands. Dropped, it has the
/// sectors not packed yet skipped, so a level closed mid open stops costing work. The last sector packed, it tells the
/// source that packing finished.
pub(crate) struct LevelLoader {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  sender: Sender<SectorLoad>,
  receiver: LoaderReceiver<SectorLoad>,
  total: u32,
  /// The most geometry each sector packs into, until taken; it answers none where the source cannot tell.
  measure: LoaderOnce<Vec<SectorMeasure>>,
  /// Whether the sectors were submitted, once the measures are in.
  is_submitted: bool,
  /// How many sectors were packed or skipped.
  finished: Arc<AtomicU32>,
  is_cancelled: Arc<AtomicBool>,
}

impl LevelLoader {
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let measuring: Arc<dyn WorldLevelSource> = Arc::clone(&source);
    Self {
      total: source.get_sector_count(),
      measure: LoaderOnce::spawn(workers, "the level's sector measure", move || {
        measuring
          .measure_sectors()
          .inspect_err(|error| {
            log::warn!("The level's sectors cannot be measured, the scene grows as they land: {error}");
          })
          .ok()
          .flatten()
      }),
      is_submitted: false,
      finished: Arc::new(AtomicU32::new(0)),
      source,
      workers: workers.clone(),
      sender,
      receiver,
      is_cancelled: Arc::new(AtomicBool::new(false)),
    }
  }

  pub(crate) fn get_total(&self) -> u32 {
    self.total
  }

  /// The sum of the sectors' measures on the call they come in, and the sectors finished since the last call, none while
  /// the measures are on their way; submits every sector on the call the measures come in.
  pub(crate) fn take(&mut self) -> SectorIntake {
    let measures: Option<Vec<SectorMeasure>> = self.measure.take();

    if self.measure.is_pending() {
      return SectorIntake {
        measure: None,
        loads: Vec::new(),
      };
    }

    if !self.is_submitted {
      self.is_submitted = true;
      self.submit(&Self::order(self.total, measures.as_deref()));
    }

    let measure: Option<SectorMeasure> = measures.map(|measures| measures.into_iter().sum());
    let loads: Vec<SectorLoad> = self.receiver.try_iter().collect();

    SectorIntake { measure, loads }
  }

  /// The order sectors are packed in: largest first by the elements their `measures` say they pack, its vertices and
  /// indices, which their packing's time follows; sectors alike, or none measured, in their own order.
  pub(crate) fn order(total: u32, measures: Option<&[SectorMeasure]>) -> Vec<u32> {
    let mut order: Vec<u32> = (0..total).collect();

    if let Some(measures) = measures {
      order.sort_by_key(|sector| {
        Reverse(measures.get(*sector as usize).map_or(0, |measure| {
          measure.baked_vertices + measure.instance_vertices + measure.indices
        }))
      });
    }

    order
  }

  /// Submits every sector in `order`.
  fn submit(&self, order: &[u32]) {
    for &sector in order {
      let total: u32 = self.total;
      let (sender, source, is_cancelled, finished) = (
        self.sender.clone(),
        Arc::clone(&self.source),
        Arc::clone(&self.is_cancelled),
        Arc::clone(&self.finished),
      );

      self.workers.submit(LoadPriority::Normal, move || {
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
        sector: StaticSector::pack(package),
      })
      .map_err(|error| error.to_string());

    if let Err(error) = &pack {
      log::error!("Sector {sector} cannot be drawn: {error}");
    }

    pack
  }
}

impl Drop for LevelLoader {
  fn drop(&mut self) {
    self.is_cancelled.store(true, Ordering::Release);
  }
}
