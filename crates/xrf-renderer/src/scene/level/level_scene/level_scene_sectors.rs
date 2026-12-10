use std::time::Instant;

use xrf_error::XrfResult;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::SectorPackage;

use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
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
    let is_opening: bool = self.is_opening();
    let most: usize = if is_opening {
      self.pending.len()
    } else {
      Self::SECTORS_OFFERED
    };
    let granted: Vec<(ProxyHandle<StaticSectorProxy>, SectorPackage)> =
      self.pending.take_granted(scheduler, most, |(_, package)| {
        let bytes: f32 = package.buffer.len() as f32;

        if is_opening {
          TimeSliceJob::new_now(&SECTOR_PASSES, Self::SECTOR_SEED, bytes)
        } else {
          TimeSliceJob::new_waiting(&SECTOR_PASSES, Self::SECTOR_SEED, bytes, Self::SECTOR_WAIT_MOST)
        }
      });

    for (handle, package) in granted {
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
  }
}
