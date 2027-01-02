use std::sync::mpsc::Sender;

use xrf_error::XrfResult;
use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers, LoaderReceiver, StagingBudget, StagingReservation};

use crate::scene::level::load::scene_backlog::SceneBacklog;
use crate::scene::level::load::scene_placed_sector::ScenePlacedSector;
use crate::scene::level::load::scene_posted_sector::ScenePostedSector;
use crate::scene::level::load::scene_staged_sector::SceneStagedSector;
use crate::scene::level::load::scene_written_sector::SceneWrittenSector;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;

/// Sectors on loader threads and the finished ones waiting to be taken, so the render thread never copies their data.
///
/// A sector goes there twice: posted, for its geometry and records (`StaticStagedSector`), and once the scene allocated
/// its ranges, for the records moved there (`ScenePlacedSector`).
pub(crate) struct SceneSectorStaging {
  sender: Sender<SceneStagedSector>,
  receiver: LoaderReceiver<SceneStagedSector>,
  written_sender: Sender<SceneWrittenSector>,
  written_receiver: LoaderReceiver<SceneWrittenSector>,
  /// Sectors sent either way and not received yet, and their pack bytes.
  sectors: u32,
  bytes: u64,
}

impl SceneSectorStaging {
  pub(crate) fn new() -> Self {
    let (sender, receiver) = LoaderReceiver::channel();
    let (written_sender, written_receiver) = LoaderReceiver::channel();

    Self {
      sender,
      receiver,
      written_sender,
      written_receiver,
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
    ScenePostedSector {
      handle,
      sector,
      is_traced,
    }: ScenePostedSector,
  ) {
    let (sender, uploads): (Sender<_>, UploadContext) = (self.sender.clone(), uploads.clone());
    let bytes: u64 = sector.get_bytes();
    let budget: StagingBudget = workers.get_staging_budget();

    self.sectors += 1;
    self.bytes += bytes;
    let _: LoadNode<()> = workers.launch_staged(LoadPriority::Normal, "sector", &[], move || {
      let mut staged: XrfResult<StaticStagedSector> = StaticStagedSector::stage(&uploads, sector);

      if is_traced && let Ok(staged) = &mut staged {
        staged.create_structures(uploads.get_device());
      }

      let reservation: StagingReservation =
        budget.reserve(staged.as_ref().map_or(0, StaticStagedSector::get_staging_bytes));
      let _ = sender.send(SceneStagedSector {
        handle,
        bytes,
        staged,
        reservation,
      });
    });
  }

  /// Takes the sectors staged since the last call, each with its handle, or the error that stopped it.
  pub(crate) fn take_staged(&mut self) -> Vec<SceneStagedSector> {
    let staged: Vec<SceneStagedSector> = self.receiver.try_iter().collect();

    for sector in &staged {
      self.sectors -= 1;
      self.bytes -= sector.bytes;
    }

    staged
  }

  /// Sends a placed sector to have its records written on `workers`.
  ///
  /// It goes ahead of the textures' loads, which would hold a few milliseconds of work back until most are read. It does
  /// not wait for the staging budget, whose bytes its geometry holds until the scene adds it.
  pub(crate) fn place(&mut self, workers: &LoadWorkers, uploads: &UploadContext, mut sector: ScenePlacedSector) {
    let (sender, uploads): (Sender<_>, UploadContext) = (self.written_sender.clone(), uploads.clone());

    self.sectors += 1;
    self.bytes += sector.bytes;
    let _: LoadNode<()> = workers.launch(LoadPriority::Critical, "sector records", &[], move || {
      let staged: XrfResult<StaticStagedRecords> = sector.placed.stage(&uploads);
      let _ = sender.send(SceneWrittenSector { sector, staged });
    });
  }

  /// Takes the sectors whose records were written since the last call.
  pub(crate) fn take_written(&mut self) -> Vec<SceneWrittenSector> {
    let written: Vec<SceneWrittenSector> = self.written_receiver.try_iter().collect();

    for SceneWrittenSector { sector, .. } in &written {
      self.sectors -= 1;
      self.bytes -= sector.bytes;
    }

    written
  }

  /// Returns the count and pack bytes of sectors on loader threads, and nothing else.
  pub(crate) fn get_backlog(&self) -> SceneBacklog {
    SceneBacklog {
      sectors: self.sectors,
      bytes: self.bytes,
      ..SceneBacklog::default()
    }
  }
}
