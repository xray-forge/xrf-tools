use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderLevelSource, RenderSector, StaticSector};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers, LoaderReceiver, StagingBudget, StagingReservation};

use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_staged_sector::LevelStagedSector;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;

/// The sectors a level's scene was posted that loader threads are staging (`StaticStagedSector`), and those staged,
/// waiting to be taken: the render thread never copies a sector's geometry.
pub(crate) struct LevelSectorStaging {
  sender: Sender<LevelStagedSector>,
  receiver: LoaderReceiver<LevelStagedSector>,
  /// Sectors sent to be staged and not received yet, and their pack bytes.
  sectors: u32,
  bytes: u64,
}

impl LevelSectorStaging {
  pub(crate) fn new() -> Self {
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      sender,
      receiver,
      sectors: 0,
      bytes: 0,
    }
  }

  /// Sends `sector` to be staged under `workers`, its level's, at their priority, its surfaces read from `source`'s
  /// shader table. It is launched rather than submitted, so a level let go stages it last rather than drops it, and the
  /// backlog it counts in always empties; as a staging load, it waits while the loads' staged bytes reach their budget.
  pub(crate) fn submit(
    &mut self,
    workers: &LoadWorkers,
    device: &wgpu::Device,
    handle: ProxyHandle<RenderSector>,
    sector: StaticSector,
    source: &Arc<dyn RenderLevelSource>,
  ) {
    let (sender, device, source): (Sender<_>, wgpu::Device, Arc<dyn RenderLevelSource>) =
      (self.sender.clone(), device.clone(), Arc::clone(source));
    let bytes: u64 = sector.package.buffer.len() as u64;
    let budget: StagingBudget = workers.get_staging_budget();

    self.sectors += 1;
    self.bytes += bytes;
    let _: LoadNode<()> = workers.launch_staged(LoadPriority::Normal, "sector", &[], move || {
      let staged: XrfResult<StaticStagedSector> = StaticStagedSector::stage(&device, sector, source.get_surfaces());
      let reservation: StagingReservation =
        budget.reserve(staged.as_ref().map_or(0, StaticStagedSector::get_staging_bytes));
      let _ = sender.send(LevelStagedSector {
        handle,
        bytes,
        staged,
        reservation,
      });
    });
  }

  /// The sectors staged since the last call, each with its handle, or why it could not be.
  pub(crate) fn take_staged(&mut self) -> Vec<LevelStagedSector> {
    let staged: Vec<LevelStagedSector> = self.receiver.try_iter().collect();

    for sector in &staged {
      self.sectors -= 1;
      self.bytes -= sector.bytes;
    }

    staged
  }

  /// Sectors still being staged and their pack bytes; it builds no structures.
  pub(crate) fn get_backlog(&self) -> LevelBacklog {
    LevelBacklog {
      sectors: self.sectors,
      bytes: self.bytes,
      structures: 0,
    }
  }
}
