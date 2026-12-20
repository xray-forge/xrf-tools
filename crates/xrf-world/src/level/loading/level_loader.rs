use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use xrf_renderer_contract::{LoadNode, LoadPriority, LoaderReceiver, RenderWorkers};
use xrf_visual::SectorSize;

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::loading::sector_packing::SectorPacking;

/// Packs a level's sectors side by side on the loader threads, every one submitted at once and the largest first, the
/// workers' one bound holding them with every other load (`RenderWorkers::submit`), and hands each to the render thread
/// as it is done. It first sizes every sector from the level's headers (`WorldLevelSource::read_sector_sizes`), and the
/// sectors are queued once the sizes and the shared reads packing takes are in (`RenderWorkers::after`,
/// `WorldLevelSource::launch_inputs`), so no sector waits on another's read: the sizes order the packing, so the largest
/// sector is not left to end the load, and size the scene's geometry before the first sector lands. Dropped, it has the
/// sectors not packed yet skipped, and none queued where the sizes are still on their way, so a level closed mid open
/// stops costing work. The last sector packed, it tells the source that packing finished.
pub(crate) struct LevelLoader {
  receiver: LoaderReceiver<SectorLoad>,
  total: u32,
  /// The most geometry each sector packs into; it holds none where the source cannot tell.
  sizes: LoadNode<Option<Vec<SectorSize>>>,
  /// Whether the sizes' sum was handed over, on the call they came in.
  is_sized: bool,
  is_cancelled: Arc<AtomicBool>,
}

impl LevelLoader {
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &RenderWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(&source);
    let total: u32 = source.get_sector_count();
    let is_cancelled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let sizes: LoadNode<Option<Vec<SectorSize>>> =
      workers.launch(LoadPriority::Critical, "the level's sector sizes", &[], move || {
        reader
          .read_sector_sizes()
          .inspect_err(|error| {
            log::warn!("The level's sectors cannot be sized, the scene grows as they land: {error}");
          })
          .ok()
          .flatten()
      });
    let inputs: Vec<LoadNode<()>> = source.launch_inputs(workers, WorldLevelRead::Sectors);
    let packing: SectorPacking = SectorPacking {
      source,
      sender,
      total,
      finished: Arc::new(AtomicU32::new(0)),
      is_cancelled: Arc::clone(&is_cancelled),
    };
    let ordered: LoadNode<Option<Vec<SectorSize>>> = sizes.clone();

    workers.after(&[&sizes, &inputs], move |workers| {
      let sizes: Option<&[SectorSize]> = ordered.get().and_then(Option::as_deref);

      packing.submit(workers, &Self::list_load_order(total, sizes));
    });

    Self {
      receiver,
      total,
      sizes,
      is_sized: false,
      is_cancelled,
    }
  }

  pub(crate) fn get_total(&self) -> u32 {
    self.total
  }

  /// The sum of the sectors' sizes on the first call after they came in, and the sectors finished since the last call;
  /// none of either while the sizes are on their way, as no sector is packed before them.
  pub(crate) fn poll(&mut self) -> LoadedSectors {
    if self.sizes.is_pending() {
      return LoadedSectors {
        size: None,
        loads: Vec::new(),
      };
    }

    let size: Option<SectorSize> = if self.is_sized {
      None
    } else {
      self.is_sized = true;
      self
        .sizes
        .get()
        .and_then(Option::as_deref)
        .map(|sizes| sizes.iter().copied().sum())
    };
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
}

impl Drop for LevelLoader {
  fn drop(&mut self) {
    self.is_cancelled.store(true, Ordering::Release);
  }
}
