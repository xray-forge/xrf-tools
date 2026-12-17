use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::{LoaderReceiver, RenderWorkers};

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_in_flight_limit::LoaderInFlightLimit;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Packs a level's sectors side by side on the loader threads, no more than the pool's width of them running or queued
/// at once (`LoaderInFlightLimit`), handing each to the render thread as it is done; the next start as the render
/// thread takes the finished ones, once a frame. Dropped, it lets go of the sectors not started yet, so a level closed
/// mid open stops costing work. The last sector packed, it tells the source that packing finished.
pub(crate) struct LevelLoader {
  source: Arc<dyn WorldLevelSource>,
  workers: RenderWorkers,
  sender: Sender<SectorLoad>,
  receiver: LoaderReceiver<SectorLoad>,
  total: u32,
  /// The sectors started, in order, and how many of them finished.
  in_flight: LoaderInFlightLimit,
  is_cancelled: Arc<AtomicBool>,
}

impl LevelLoader {
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let mut loader: Self = Self {
      total: source.get_sector_count(),
      source,
      workers: workers.clone(),
      sender,
      receiver,
      in_flight: LoaderInFlightLimit::new(workers),
      is_cancelled: Arc::new(AtomicBool::new(false)),
    };

    loader.refill();

    loader
  }

  pub(crate) fn get_total(&self) -> u32 {
    self.total
  }

  /// The sectors finished since the last call, at most `limit` of them; starts as many more as finished since the last
  /// call, whether or not they are taken yet.
  pub(crate) fn take(&mut self, limit: usize) -> Vec<SectorLoad> {
    let taken: Vec<SectorLoad> = self.receiver.try_iter().take(limit).collect();

    self.refill();

    taken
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

  /// One sector packed, with what its surfaces draw.
  fn pack(source: &dyn WorldLevelSource, sector: u32) -> Result<PackedSector, String> {
    let pack: Result<PackedSector, String> = source
      .pack_sector(sector)
      .map(|package| PackedSector {
        tally: SurfaceTally::measure(&package),
        package,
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
