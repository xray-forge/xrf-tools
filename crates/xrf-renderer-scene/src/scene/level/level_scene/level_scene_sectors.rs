use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::{RenderSector, RenderSectorFailure};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::StagingReservation;

use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::load::level_placed_sector::LevelPlacedSector;
use crate::scene::level::load::level_staged_sector::LevelStagedSector;
use crate::scene::level::load::level_written_sector::LevelWrittenSector;
use crate::scene::static_scene::item::sector::static_staged_records::StaticStagedRecords;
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

  /// Adds the sectors whose records the loader threads have written, then places the waiting ones, whose records are
  /// written next. None is placed until the geometry has grown for them.
  ///
  /// A loading level places them in order while `slice` lasts. Otherwise `scheduler` grants the first `SECTORS_OFFERED`
  /// by their bytes, and each waits at most `SECTOR_WAIT_MOST` frames. Failed sectors are kept for the world's feedback.
  pub(super) fn add_sectors(
    &mut self,
    context: &mut StaticItemContext<'_>,
    slice: &TimeSlice,
    scheduler: &mut TimeSliceScheduler,
  ) {
    xrf_profiler::scope!("add sectors");

    for LevelWrittenSector { sector, staged } in self.staging.take_written() {
      self.add_sector(context, sector, staged);
    }

    for LevelStagedSector {
      handle,
      staged,
      reservation,
      ..
    } in self.staging.take_staged()
    {
      match staged {
        Ok(staged) => self.pending.push((handle, staged, reservation)),
        Err(error) => self.fail_sector(handle, &error),
      }
    }

    for growth in self.geometry.take_grown() {
      self.statics.geometry.adopt(context.encoder, growth);
    }

    if self.geometry.is_growing() {
      return;
    }

    if self.is_loading() {
      while let Some((handle, sector, reservation)) = self.pending.pop_within(slice) {
        self.place_sector(context, handle, sector, reservation);
      }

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

    for (handle, sector, reservation) in granted {
      self.place_sector(context, handle, sector, reservation);
    }
  }

  /// Allocates a sector's ranges in the scene and sends it to have its records written there.
  fn place_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    handle: ProxyHandle<RenderSector>,
    sector: StaticStagedSector,
    reservation: StagingReservation,
  ) {
    xrf_profiler::scope!("place sector");

    let StaticStagedSector {
      records,
      pages,
      structures,
      bytes,
    } = sector;

    match self.statics.place_sector(context, self.source.get_materials(), records) {
      Ok(placed) => self.staging.place(
        &self.workers,
        context.textures.get_uploads(),
        LevelPlacedSector {
          handle,
          bytes,
          placed,
          geometry: pages,
          structures,
          reservation,
        },
      ),
      Err(error) => self.fail_sector(handle, &error),
    }
  }

  /// Adds one sector and times it.
  fn add_sector(
    &mut self,
    context: &mut StaticItemContext<'_>,
    LevelPlacedSector {
      handle,
      placed,
      geometry,
      structures,
      reservation,
      ..
    }: LevelPlacedSector,
    staged: XrfResult<StaticStagedRecords>,
  ) {
    xrf_profiler::scope!("add sector");

    let started: Instant = Instant::now();
    let index: u32 = placed.records.sector;
    let added: XrfResult = self.statics.add_sector(context.encoder, handle, placed, staged);

    // The frame's encoder is submitted after the scene flushes the sector's copies.
    for page in geometry {
      page.recall(context.encoder);
    }

    drop(reservation);

    self.sector_time = started.elapsed().as_secs_f32() * 1000.0;

    match added {
      Ok(()) => {
        if let (Some(trace), Some(structures)) = (&mut self.trace, structures) {
          trace.put_staged(index, structures);
        }
      }
      Err(error) => self.fail_sector(handle, &error),
    }
  }

  /// Keeps a sector that could not be added for the world's feedback.
  fn fail_sector(&mut self, handle: ProxyHandle<RenderSector>, error: &XrfError) {
    log::warn!("Native viewport could not add a sector: {error}");

    self.sector_failures.push(RenderSectorFailure {
      handle,
      reason: error.to_string(),
    });
  }
}
