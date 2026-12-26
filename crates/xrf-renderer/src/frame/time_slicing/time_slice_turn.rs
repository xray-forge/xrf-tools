use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;

/// Offer and wait of one owner's recurring work, kept beside what it draws.
///
/// In a frame with work the owner calls `offer` and then `take`; in a frame without any it calls `rest`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TimeSliceTurn {
  /// This frame's offer, until its grant is taken.
  ticket: Option<TimeSliceTicket>,
  /// Offer whose grant was taken last, for `settle`.
  taken: Option<TimeSliceTicket>,
  /// Minimum granted parts that end the wait.
  parts_least: u32,
  /// Frames waited so far.
  waited: u32,
  /// Whether the last grant was not drawn, so the next offer must draw at once.
  is_owed: bool,
}

impl TimeSliceTurn {
  /// Offers the job to `scheduler` with the frames waited so far.
  pub(crate) fn offer(&mut self, scheduler: &mut TimeSliceScheduler, job: TimeSliceJob) {
    let job: TimeSliceJob = if std::mem::take(&mut self.is_owed) {
      TimeSliceJob { wait_most: 0, ..job }
    } else {
      job
    };

    self.ticket = Some(scheduler.offer_waited(job, self.waited));
    self.parts_least = job.parts_least;
  }

  /// Marks the grant taken this frame as not drawn, when the frame had no room for it (`ShadowCulls::claim_slot`); the
  /// next offer then draws at once, whatever the budget.
  pub(crate) fn defer(&mut self) {
    self.is_owed = true;
  }

  /// Returns whether the last grant was not drawn, so the next offer draws at once.
  pub(crate) fn is_owed(&self) -> bool {
    self.is_owed
  }

  /// Resets the turn in a frame without work, so the next offer starts a new wait.
  pub(crate) fn rest(&mut self) {
    *self = Self::default();
  }

  /// Takes the parts granted to this frame's offer, or zero without an offer.
  ///
  /// Fewer than the job's minimum parts keep it waiting, so partial grants still hold the minimum pace.
  pub(crate) fn take(&mut self, scheduler: &TimeSliceScheduler) -> u32 {
    // An offer left from an earlier frame, whose view then drew nothing, does not count.
    let Some(ticket) = self
      .ticket
      .take()
      .filter(|ticket| ticket.frame == scheduler.get_frame())
    else {
      return 0;
    };
    let granted: u32 = scheduler.get_granted_parts(ticket);

    self.taken = Some(ticket);

    self.waited = if granted >= self.parts_least {
      0
    } else {
      self.waited + 1
    };

    granted
  }

  /// Corrects this frame's taken grant to the `units` actually drawn (`TimeSliceScheduler::settle`).
  pub(crate) fn settle(&self, scheduler: &mut TimeSliceScheduler, units: f32) {
    if let Some(ticket) = self.taken {
      scheduler.settle(ticket, units);
    }
  }

  /// Returns the frames waited so far.
  #[cfg(test)]
  pub(crate) fn get_waited(&self) -> u32 {
    self.waited
  }
}
