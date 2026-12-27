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
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;

/// Job name of adding a sector. No timer measures it, so its cost stays at the seed.
static SECTOR_PASSES: [&str; 1] = ["sector add"];

impl LevelScene {
  /// Most sectors offered a frame once the level stands, the seed cost in milliseconds a byte, and the most frames a
  /// sector waits.
  const SECTORS_OFFERED: usize = 8;
  const SECTOR_SEED: f32 = 1e-7;
  const SECTOR_WAIT_MOST: u32 = 4;
  /// Render thread time a frame spends adding sectors while the level loads: half a frame at 60 frames a second.
  const LOADING_SLICE: Duration = Duration::from_millis(8);

  /// Adds the waiting sectors.
  ///
  /// A loading level adds them in order for `LOADING_SLICE`, at least one a frame. Otherwise `scheduler` grants the
  /// first `SECTORS_OFFERED` by their bytes, and each waits at most `SECTOR_WAIT_MOST` frames. Failed sectors are kept
  /// for the world's feedback.
  pub(super) fn add_sectors(&mut self, context: &mut StaticItemContext<'_>, scheduler: &mut TimeSliceScheduler) {
    xrf_profiler::scope!("add sectors");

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
        self.add_sector(context, handle, sector);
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
            staged.bytes as f32,
            Self::SECTOR_WAIT_MOST,
          )
        });

    for (handle, sector, _reservation) in granted {
      self.add_sector(context, handle, sector);
    }
  }

  /// Adds one sector and times it; a failed one is kept for the world's feedback.
  fn add_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    handle: ProxyHandle<RenderSector>,
    sector: StaticStagedSector,
  ) {
    xrf_profiler::scope!("add sector");

    let started: Instant = Instant::now();
    let StaticStagedSector {
      records,
      staging,
      structures,
      ..
    } = sector;
    let index: u32 = records.sector;
    let added: XrfResult = self
      .statics
      .add_sector(context, self.source.get_surfaces(), handle, records);

    // The frame's encoder is submitted after the scene flushes the sector's copies.
    if let Some(staging) = staging {
      staging.recall(context.encoder);
    }

    self.sector_time = started.elapsed().as_secs_f32() * 1000.0;

    match added {
      Ok(()) => {
        if let (Some(trace), Some(structures)) = (&mut self.trace, structures) {
          trace.put_staged(index, structures);
        }
      }
      Err(error) => self.sector_failures.push(RenderSectorFailure {
        handle,
        reason: error.to_string(),
      }),
    }
  }
}
