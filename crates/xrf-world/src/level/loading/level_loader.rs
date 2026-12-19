use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::{LoaderReceiver, RenderWorkers, StaticSector};
use xrf_visual::SectorMeasure;

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_in_flight_limit::LoaderInFlightLimit;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_intake::SectorIntake;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Packs a level's sectors side by side on the loader threads, no more than `ROUNDS_IN_FLIGHT` of the pool's width of
/// them running or queued at once (`LoaderInFlightLimit`), handing each to the render thread as it is done; the next start as the render
/// thread takes the finished ones, once a frame. It first measures every sector from the level's headers
/// (`WorldLevelSource::measure_sectors`) and hands nothing over until that measure is in, so the scene sizes its
/// geometry before the first sector lands. Dropped, it lets go of the sectors not started yet, so a level closed
/// mid open stops costing work. The last sector packed, it tells the source that packing finished.
pub(crate) struct LevelLoader {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  sender: Sender<SectorLoad>,
  receiver: LoaderReceiver<SectorLoad>,
  total: u32,
  /// The most geometry every sector packs into, until taken; it answers none where the source cannot tell.
  measure: LoaderOnce<SectorMeasure>,
  /// The sectors started, in order, and how many of them finished.
  in_flight: LoaderInFlightLimit,
  is_cancelled: Arc<AtomicBool>,
}

impl LevelLoader {
  /// Rounds of the pool's width of sectors started at once. Its next start once a frame, a level that opens under long
  /// frames, as those building acceleration structures, got one round of mostly small sectors a frame through: Zaton
  /// took its 118 sectors in 0.73 s of 0.23 s of work. Four rounds take them in 0.55 s, all resident 0.1 s sooner, and
  /// hold other work, as the models', back no longer than one round did.
  pub(crate) const ROUNDS_IN_FLIGHT: u32 = 4;

  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let measuring: Arc<dyn WorldLevelSource> = Arc::clone(&source);
    let mut loader: Self = Self {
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
      source,
      workers: workers.clone(),
      sender,
      receiver,
      in_flight: LoaderInFlightLimit::new(workers, Self::ROUNDS_IN_FLIGHT),
      is_cancelled: Arc::new(AtomicBool::new(false)),
    };

    loader.refill();

    loader
  }

  pub(crate) fn get_total(&self) -> u32 {
    self.total
  }

  /// The sectors' measure the call it comes in, and the sectors finished since the last call, none while the measure
  /// is on its way; starts as many more as finished.
  pub(crate) fn take(&mut self) -> SectorIntake {
    let measure: Option<SectorMeasure> = self.measure.take();

    if self.measure.is_pending() {
      return SectorIntake {
        measure,
        loads: Vec::new(),
      };
    }

    let loads: Vec<SectorLoad> = self.receiver.try_iter().collect();

    self.refill();

    SectorIntake { measure, loads }
  }

  /// Starts the next sectors while the pool's width of them are not packing.
  fn refill(&mut self) {
    while self.in_flight.get_started() < self.total
      && let Some(finished) = self.in_flight.start()
    {
      let (sector, total): (u32, u32) = (self.in_flight.get_started() - 1, self.total);
      let (sender, source, is_cancelled) = (
        self.sender.clone(),
        Arc::clone(&self.source),
        Arc::clone(&self.is_cancelled),
      );

      self.workers.spawn(move || {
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
