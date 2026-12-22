use crate::feature::weather::sky::prefilter::sky_prefilter_pass::SkyPrefilterPass;
use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;

/// When a prefiltered sky cube is filled again: at once when it holds nothing; in parts, one a frame, while the
/// reflection probe fills its first mip, but every part at once the frame the probe draws the faces it held none of;
/// else whole after `WAIT_LEAST` frames and within `WAIT_MOST` more, as the sky and its light move slowly.
#[derive(Default)]
pub(crate) struct SkyRefill {
  turn: TimeSliceTurn,
  /// Whether the cube was filled since it was made.
  is_filled: bool,
  /// Whether the refill under way is cut in parts, and its parts filled.
  is_cut: bool,
  parts_filled: u32,
  /// Frames since the last refill ended, up to those waited before the next is offered.
  rested: u32,
  /// The parts this frame fills.
  drawn: Option<SkyRefillParts>,
}

impl SkyRefill {
  /// Frames a filled cube waits before a refill whole is offered, so spare budget does not refill a slow sky every
  /// frame.
  const WAIT_LEAST: u32 = 4;
  /// Frames an offered refill whole waits at most.
  const WAIT_MOST: u32 = 4;
  /// Parts of a refill in parts offered a frame: its cost spread over the frames a refill whole rested and waited,
  /// rather than landing on one of them.
  const PACE: u32 = 1;
  /// Milliseconds a refill costs before the timer measured one.
  const SEED: f32 = 0.2;

  /// Fills nothing until this frame's offer is granted.
  pub(crate) fn begin_frame(&mut self) {
    self.drawn = None;
  }

  /// Offers `scheduler` a refill: whole at once when the cube holds nothing. Where the reflection probe fills the first
  /// mip (`is_probed`) a refill is cut in `SkyRefillParts::PARTS`, offered `PACE` a frame, one refill after another,
  /// but started over and offered whole at once where the probe this frame draws every face it held none of
  /// (`is_probe_completing`), as after a cut, so the rougher mips never blur faces of where the camera was; else drawn
  /// whole after its rest. A refill begun the other way starts again.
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
      // Whatever the budget: waiting, the probe's bands, nearer their deadline, took the budget first and held a refill
      // in parts to a part every few frames.
      TimeSliceJob::new_now(&SkyPrefilterPass::PASSES, Self::SEED, offered as f32 / parts as f32)
    };

    // The parts offered past their wait draw at once, as a refill whole did.
    self.turn.offer(scheduler, job.in_parts(offered, offered));
  }

  /// Takes the parts `scheduler` granted: a refill granted fewer parts than it offered waits a frame more, and one
  /// granted its last part rests.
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

  /// Forgets what it holds, lit by a lighting since cut from: it fills again as one never filled, whole at once.
  pub(crate) fn forget(&mut self) {
    self.is_filled = false;
    self.parts_filled = 0;
  }

  /// Forgets what this frame filled, where its frame was not submitted: the cube holds nothing it can be read by, and
  /// fills whole again at once.
  pub(crate) fn abandon_frame(&mut self) {
    if self.drawn.is_some() {
      self.forget();
    }
  }

  /// The parts this frame fills.
  pub(crate) fn get_drawn(&self) -> Option<SkyRefillParts> {
    self.drawn
  }

  /// The parts the refill under way is cut in.
  fn count_parts(&self) -> u32 {
    if self.is_cut { SkyRefillParts::PARTS } else { 1 }
  }
}
