use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;
use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;

/// Schedule of the refills of a prefiltered sky cube.
///
/// An empty cube is filled at once. While the reflection probe fills the first mip, a refill runs in parts, one a
/// frame, and whole in the frame the probe completes its faces. Otherwise a refill is whole, after `WAIT_LEAST` frames
/// and within `WAIT_MOST` more, as the sky changes slowly.
#[derive(Default)]
pub(crate) struct SkyRefill {
  turn: TimeSliceTurn,
  /// Whether the cube has been filled since it was created or forgotten.
  is_filled: bool,
  /// Whether the current refill runs in parts, then the parts already filled.
  is_cut: bool,
  parts_filled: u32,
  /// Frames since the last refill, counted up to `WAIT_LEAST`.
  rested: u32,
  /// Parts that this frame fills.
  drawn: Option<SkyRefillParts>,
}

impl SkyRefill {
  /// Frames a filled cube waits before the next whole refill is offered, so spare budget is not spent on a slow sky
  /// every frame.
  const WAIT_LEAST: u32 = 4;
  /// Most frames an offered whole refill waits.
  const WAIT_MOST: u32 = 4;
  /// Parts offered in a frame by a refill in parts, which spreads its cost over the frames.
  const PACE: u32 = 1;
  /// Milliseconds of a refill before the timer has measured one.
  const SEED: f32 = 0.2;

  /// Clears the parts to fill until this frame's offer is granted.
  pub(crate) fn begin_frame(&mut self) {
    self.drawn = None;
  }

  /// Offers `scheduler` a refill; an empty cube is offered whole, at once.
  ///
  /// With a reflection probe (`is_probed`) the refill runs in `SkyRefillParts::PARTS`, `PACE` a frame, one refill after
  /// another. When the probe draws its last missing faces this frame (`is_probe_completing`), as after a cut, the
  /// refill restarts and is offered whole at once, so the rougher mips never blur faces of the old place. Without a
  /// probe a refill is whole and follows its rest. Switching between the two starts the refill again.
  pub(crate) fn offer(&mut self, scheduler: &mut TimeSliceScheduler, is_probed: bool, is_probe_completing: bool) {
    if self.is_cut != is_probed || is_probed && is_probe_completing {
      self.is_cut = is_probed;
      self.parts_filled = 0;
    }

    if self.is_filled && !self.is_cut && self.rested < Self::WAIT_LEAST {
      self.rested += 1;

      return;
    }

    let parts: u32 = self.count_parts();
    let left: u32 = parts - self.parts_filled;
    let offered: u32 = if self.is_filled && self.is_cut && !is_probe_completing {
      Self::PACE.min(left)
    } else {
      left
    };
    let job: TimeSliceJob = if self.is_filled && !self.is_cut {
      TimeSliceJob::new_waiting(&SkyPrefilterPass::PASSES, Self::SEED, 1.0, Self::WAIT_MOST)
    } else {
      // Drawn whatever the budget: as a waiting job it would lose the budget to the probe's bands, whose deadline is
      // nearer, and fill one part every few frames.
      TimeSliceJob::new_now(&SkyPrefilterPass::PASSES, Self::SEED, offered as f32 / parts as f32)
    };

    // Parts past their wait are drawn at once, as a whole refill is.
    self.turn.offer(scheduler, job.in_parts(offered, offered));
  }

  /// Takes the parts that `scheduler` granted; the refill ends with its last part, and the rest starts.
  pub(crate) fn commit(&mut self, scheduler: &TimeSliceScheduler) {
    let granted: u32 = self.turn.take(scheduler);

    if granted == 0 {
      return;
    }

    self.drawn = Some(SkyRefillParts {
      first: self.parts_filled,
      count: granted,
      is_cut: self.is_cut,
    });
    self.parts_filled += granted;

    if self.parts_filled >= self.count_parts() {
      self.is_filled = true;
      self.parts_filled = 0;
      self.rested = 0;
    }
  }

  /// Marks the cube empty after a cut of the lighting, so it is filled again whole at once.
  pub(crate) fn forget(&mut self) {
    self.is_filled = false;
    self.parts_filled = 0;
  }

  /// Marks the cube empty when a frame that filled any of it was not submitted, so it is filled again whole at once.
  pub(crate) fn abandon_frame(&mut self) {
    if self.drawn.is_some() {
      self.forget();
    }
  }

  /// Returns the parts that this frame fills.
  pub(crate) fn get_drawn(&self) -> Option<SkyRefillParts> {
    self.drawn
  }

  /// Returns the number of parts of the current refill.
  fn count_parts(&self) -> u32 {
    if self.is_cut { SkyRefillParts::PARTS } else { 1 }
  }
}
