use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderSector, RenderSectorFailure};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::StagingReservation;

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_queue::TimeSliceQueue;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::load::level_staged_sector::LevelStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_staged_sector::StaticStagedSector;

/// What taking a sector in is named as a job: nothing the timer measures, so its cost stays its seed.
static SECTOR_PASSES: [&str; 1] = ["sector add"];

impl LevelScene {
  /// Sectors offered at most a frame once the level stands; milliseconds a byte of one costs to take in (its geometry
  /// written and, traced, its acceleration structure built), and frames one waits at most.
  const SECTORS_OFFERED: usize = 8;
  const SECTOR_SEED: f32 = 1e-7;
  const SECTOR_WAIT_MOST: u32 = 4;
  /// The render thread's time each frame gives to taking in the sectors of a level that loads (`LevelScene::is_loading`).
  /// Half a frame at 60 frames a second leaves the rest of the frame its pace.
  const LOADING_SLICE: Duration = Duration::from_millis(8);

  /// Takes in the sectors waiting. While the level loads, it takes them in order for `LOADING_SLICE`, at least one a
  /// frame. Otherwise `scheduler` grants the first `SECTORS_OFFERED` by their bytes in a round of their
  /// own, and each waits at most `SECTOR_WAIT_MOST` frames. Sectors that fail are kept for the world to be told of.
  pub(super) fn add_sectors(&mut self, context: &mut StaticItemContext<'_>, scheduler: &mut TimeSliceScheduler) {
    for LevelStagedSector {
      handle,
      staged,
      reservation,
      ..
    } in self.staging.take_staged()
    {
      match staged {
        Ok(staged) => self.pending.push((handle, staged, reservation)),
        Err(error) => {
          log::warn!("Native viewport could not stage a sector: {error}");

          self.sector_failures.push(RenderSectorFailure {
            handle,
            reason: error.to_string(),
          });
        }
      }
    }

    if self.is_loading() {
      let mut pending: TimeSliceQueue<(ProxyHandle<RenderSector>, StaticStagedSector, StagingReservation)> =
        std::mem::replace(&mut self.pending, TimeSliceQueue::new());

      pending.take_within(Self::LOADING_SLICE, |(handle, sector, _reservation)| {
        self.add_sector(context, handle, &sector);
      });
      self.pending = pending;

      return;
    }

    let granted: Vec<(ProxyHandle<RenderSector>, StaticStagedSector, StagingReservation)> =
      self
        .pending
        .take_granted(scheduler, Self::SECTORS_OFFERED, |(_, staged, _)| {
          TimeSliceJob::new_waiting(
            &SECTOR_PASSES,
            Self::SECTOR_SEED,
            staged.package.buffer.len() as f32,
            Self::SECTOR_WAIT_MOST,
          )
        });

    for (handle, sector, _reservation) in granted {
      self.add_sector(context, handle, &sector);
    }
  }

  /// Takes in one sector, timing it; one that fails is kept for the world to be told of.
  fn add_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    handle: ProxyHandle<RenderSector>,
    sector: &StaticStagedSector,
  ) {
    let started: Instant = Instant::now();
    let added: XrfResult = self
      .statics
      .add_sector(context, self.source.get_surfaces(), handle, sector);

    self.sector_time = started.elapsed().as_secs_f32() * 1000.0;

    if let Err(error) = added {
      self.sector_failures.push(RenderSectorFailure {
        handle,
        reason: error.to_string(),
      });
    }
  }
}
