use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;

use xrf_renderer_contract::StaticSectorSize;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers, LoaderReceiver};

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::loading::sector_packing::SectorPacking;

/// Packs a level's sectors on the loader threads, largest first, and hands each to the render thread when done.
///
/// The sectors are queued once their sizes (`WorldSceneSource::read_sector_sizes`) and the shared inputs of packing
/// (`WorldSceneSource::launch_inputs`) are read, so none waits on another's read. The sizes keep the largest sector
/// from ending the load, and size the scene's geometry before the first sector arrives. Loads run under the level's
/// handle, so closing the level drops the sectors not yet started. The source is told once the last sector is packed.
pub(crate) struct LevelLoader {
  receiver: LoaderReceiver<SectorLoad>,
  total: u32,
  /// Upper bound of the geometry each sector packs into; `None` inside when the source cannot tell.
  sizes: LoadNode<Option<Vec<StaticSectorSize>>>,
  /// Whether the sum of the sizes was handed over.
  is_sized: bool,
}

impl LevelLoader {
  pub(crate) fn start(source: Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let reader: Arc<dyn WorldSceneSource> = Arc::clone(&source);
    let total: u32 = source.get_sector_count();
    let sizes: LoadNode<Option<Vec<StaticSectorSize>>> =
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
    };
    let ordered: LoadNode<Option<Vec<StaticSectorSize>>> = sizes.clone();

    workers.after(&[&sizes, &inputs], move |workers| {
      let sizes: Option<&[StaticSectorSize]> = ordered.get().and_then(Option::as_deref);

      packing.submit(workers, &Self::list_load_order(total, sizes));
    });

    Self {
      receiver,
      total,
      sizes,
      is_sized: false,
    }
  }

  pub(crate) fn get_total(&self) -> u32 {
    self.total
  }

  /// Takes the sectors finished since the last call, with the sum of all sector sizes on the first call after they were
  /// read.
  ///
  /// Returns nothing until the sizes are read, since no sector is packed before them.
  pub(crate) fn poll(&mut self) -> LoadedSectors {
    if self.sizes.is_pending() {
      return LoadedSectors {
        size: None,
        loads: Vec::new(),
      };
    }

    let size: Option<StaticSectorSize> = if self.is_sized {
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

  /// Returns the packing order: largest first by vertices and indices, which packing time follows.
  ///
  /// Equal sectors, and all sectors when there are no sizes, keep their own order.
  pub(crate) fn list_load_order(total: u32, sizes: Option<&[StaticSectorSize]>) -> Vec<u32> {
    let mut order: Vec<u32> = (0..total).collect();

    if let Some(sizes) = sizes {
      order.sort_by_key(|sector| {
        Reverse(
          sizes
            .get(*sector as usize)
            .map_or(0, |size| size.baked_vertices + size.mesh_vertices + size.indices),
        )
      });
    }

    order
  }
}
