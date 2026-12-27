use std::sync::mpsc::Sender;

use xrf_error::XrfResult;
use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers, LoaderReceiver, StagingBudget, StagingReservation};

use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_posted_sector::LevelPostedSector;
use crate::scene::level::load::level_staged_sector::LevelStagedSector;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;

/// Sectors being staged on loader threads (`StaticStagedSector`) and the staged ones waiting to be taken, so the render
/// thread never copies sector geometry.
pub(crate) struct LevelSectorStaging {
  sender: Sender<LevelStagedSector>,
  receiver: LoaderReceiver<LevelStagedSector>,
  /// Sectors sent and not received yet, and their pack bytes.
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

  /// Sends a posted sector to be staged on `workers`.
  ///
  /// The job is launched, not submitted, so a released level stages it last instead of dropping it, and the backlog
  /// always empties. It waits while staged bytes are at their budget.
  pub(crate) fn submit(
    &mut self,
    workers: &LoadWorkers,
    uploads: &UploadContext,
    LevelPostedSector {
      handle,
      sector,
      source,
      is_traced,
    }: LevelPostedSector,
  ) {
    let (sender, uploads): (Sender<_>, UploadContext) = (self.sender.clone(), uploads.clone());
    let bytes: u64 = sector.package.buffer.len() as u64;
    let budget: StagingBudget = workers.get_staging_budget();

    self.sectors += 1;
    self.bytes += bytes;
    let _: LoadNode<()> = workers.launch_staged(LoadPriority::Normal, "sector", &[], move || {
      let mut staged: XrfResult<StaticStagedSector> =
        StaticStagedSector::stage(&uploads, sector, source.get_surfaces());

      if is_traced && let Ok(staged) = &mut staged {
        staged.create_structures(uploads.get_device());
      }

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

  /// Takes the sectors staged since the last call, each with its handle, or the error that stopped it.
  pub(crate) fn take_staged(&mut self) -> Vec<LevelStagedSector> {
    let staged: Vec<LevelStagedSector> = self.receiver.try_iter().collect();

    for sector in &staged {
      self.sectors -= 1;
      self.bytes -= sector.bytes;
    }

    staged
  }

  /// Returns the count and pack bytes of sectors still being staged, and nothing else.
  pub(crate) fn get_backlog(&self) -> LevelBacklog {
    LevelBacklog {
      sectors: self.sectors,
      bytes: self.bytes,
      ..LevelBacklog::default()
    }
  }
}
