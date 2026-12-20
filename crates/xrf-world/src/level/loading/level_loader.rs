use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;

use xrf_renderer_contract::{LoadPriority, LoaderReceiver, RenderWorkers, StaticSector};
use xrf_visual::SectorSize;

use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Packs a level's sectors side by side on the loader threads, every one submitted at once and the largest first, the
/// workers' one bound holding them with every other load (`RenderWorkers::submit`), and hands each to the render thread
/// as it is done. It first sizes every sector from the level's headers (`WorldLevelSource::read_sector_sizes`),
/// packing nothing and handing nothing over until those sizes are in: they order the packing, so the largest sector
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
  sizes: LoaderOnce<Vec<SectorSize>>,
  /// Whether the sectors were submitted, once the sizes are in.
  is_submitted: bool,
  /// How many sectors were packed or skipped.
  finished: Arc<AtomicU32>,
  is_cancelled: Arc<AtomicBool>,
}

impl LevelLoader {
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(&source);
    Self {
      total: source.get_sector_count(),
      sizes: LoaderOnce::spawn(workers, "the level's sector sizes", move || {
        reader
          .read_sector_sizes()
          .inspect_err(|error| {
            log::warn!("The level's sectors cannot be sized, the scene grows as they land: {error}");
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

  /// The sum of the sectors' sizes on the call they come in, and the sectors finished since the last call, none while
  /// the sizes are on their way; submits every sector on the call the sizes come in.
  pub(crate) fn poll(&mut self) -> LoadedSectors {
    let sizes: Option<Vec<SectorSize>> = self.sizes.take();

    if self.sizes.is_pending() {
      return LoadedSectors {
        size: None,
        loads: Vec::new(),
      };
    }

    if !self.is_submitted {
      self.is_submitted = true;
      self.submit(&Self::list_load_order(self.total, sizes.as_deref()));
    }

    let size: Option<SectorSize> = sizes.map(|sizes| sizes.into_iter().sum());
    let loads: Vec<SectorLoad> = self.receiver.try_iter().collect();

    LoadedSectors { size, loads }
  }

  /// The order sectors are packed in: largest first by the elements their `sizes` say they pack, its vertices and
  /// indices, which their packing's time follows; sectors alike, or with no sizes, in their own order.
  pub(crate) fn list_load_order(total: u32, sizes: Option<&[SectorSize]>) -> Vec<u32> {
    let mut order: Vec<u32> = (0..total).collect();

    if let Some(sizes) = sizes {
      order.sort_by_key(|sector| {
        Reverse(
          sizes
            .get(*sector as usize)
            .map_or(0, |size| size.baked_vertices + size.instance_vertices + size.indices),
        )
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
        sector: StaticSector::from(package),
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
