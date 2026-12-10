use std::collections::VecDeque;
use std::time::Instant;

use xrf_error::XrfResult;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::SectorPackage;

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::host::world::feedback::render_sector_failure::RenderSectorFailure;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_sector_proxy::StaticSectorProxy;

/// What taking a sector in is named as a job: nothing the timer measures, so its cost stays its seed.
static SECTOR_PASSES: [&str; 1] = ["sector add"];

impl LevelScene {
  /// Sectors offered at most a frame once the level stands; milliseconds a byte of one costs to take in (its geometry
  /// written and, traced, its acceleration structure built), and frames one waits at most.
  const SECTORS_OFFERED: usize = 8;
  const SECTOR_SEED: f32 = 1e-7;
  const SECTOR_WAIT_MOST: u32 = 4;

  /// Takes in the sectors waiting as `scheduler` grants them, in a round of their own: every one while the level opens,
  /// so it opens as fast as it streams; once it stands, the first `SECTORS_OFFERED` by their bytes, each waiting at
  /// most `SECTOR_WAIT_MOST` frames. Those it could not take in are kept for the world to be told of.
  pub(super) fn add_sectors(&mut self, context: &mut StaticItemContext<'_>, scheduler: &mut TimeSliceScheduler) {
    if self.pending.is_empty() {
      return;
    }

    let is_opening: bool = self.is_opening();
    let count: usize = if is_opening {
      self.pending.len()
    } else {
      self.pending.len().min(Self::SECTORS_OFFERED)
    };
    let tickets: Vec<TimeSliceTicket> = self
      .pending
      .iter()
      .take(count)
      .map(|(_, package)| {
        let bytes: f32 = package.buffer.len() as f32;

        scheduler.offer(if is_opening {
          TimeSliceJob::new_now(&SECTOR_PASSES, Self::SECTOR_SEED, bytes)
        } else {
          TimeSliceJob::new_waiting(
            &SECTOR_PASSES,
            Self::SECTOR_SEED,
            bytes,
            self.waited,
            Self::SECTOR_WAIT_MOST,
          )
        })
      })
      .collect();

    scheduler.grant();

    let later: VecDeque<(ProxyHandle<StaticSectorProxy>, SectorPackage)> = self.pending.split_off(count);
    let offered: VecDeque<(ProxyHandle<StaticSectorProxy>, SectorPackage)> = std::mem::take(&mut self.pending);

    for ((handle, package), ticket) in offered.into_iter().zip(tickets) {
      if !scheduler.is_granted(ticket) {
        self.pending.push_back((handle, package));

        continue;
      }

      let started: Instant = Instant::now();
      let added: XrfResult = self
        .statics
        .add_sector(context, self.source.get_surfaces(), handle, &package);

      self.sector_time = started.elapsed().as_secs_f32() * 1000.0;

      if let Err(error) = added {
        self.sector_failures.push(RenderSectorFailure {
          handle,
          reason: error.to_string(),
        });
      }
    }

    self.waited = if self.pending.is_empty() { 0 } else { self.waited + 1 };
    self.pending.extend(later);
  }
}
