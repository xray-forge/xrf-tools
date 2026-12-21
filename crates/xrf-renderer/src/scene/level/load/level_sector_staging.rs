use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderLevelSource, RenderSector, StaticSector};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};

use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;

/// The sectors a level's scene was posted that loader threads are staging (`StaticStagedSector`), and those staged,
/// waiting to be taken: the render thread never copies a sector's geometry.
pub(crate) struct LevelSectorStaging {
  /// Each staged sector with its handle and pack bytes, or why it could not be staged.
  sender: Sender<(ProxyHandle<RenderSector>, u64, XrfResult<StaticStagedSector>)>,
  receiver: LoaderReceiver<(ProxyHandle<RenderSector>, u64, XrfResult<StaticStagedSector>)>,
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

  /// Sends `sector` to be staged on `workers`, at the priority of the loads a level shows, its surfaces read from
  /// `source`'s shader table.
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

    self.sectors += 1;
    self.bytes += bytes;
    workers.submit(LoadPriority::Normal, move || {
      let _ = sender.send((
        handle,
        bytes,
        StaticStagedSector::stage(&device, sector, source.get_surfaces()),
      ));
    });
  }

  /// The sectors staged since the last call, each with its handle, or why it could not be.
  pub(crate) fn take_staged(&mut self) -> Vec<(ProxyHandle<RenderSector>, XrfResult<StaticStagedSector>)> {
    self
      .receiver
      .try_iter()
      .map(|(handle, bytes, staged)| {
        self.sectors -= 1;
        self.bytes -= bytes;

        (handle, staged)
      })
      .collect()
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
