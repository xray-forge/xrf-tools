use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;

/// One owner's turn at work drawn once in so many frames: its offer this frame and the frames it has waited. Owned
/// beside what it draws, so a wait ends with it. A frame it offers it either `take`s what was granted, or draws none;
/// a frame it wants nothing it `rest`s.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TimeSliceTurn {
  /// This frame's offer, until what it was granted is taken.
  ticket: Option<TimeSliceTicket>,
  /// The offer whose grant was taken last, which its owner may settle.
  taken: Option<TimeSliceTicket>,
  /// The parts of it that end the wait.
  parts_least: u32,
  /// Frames it has waited for them.
  waited: u32,
  /// Whether its last grant went undrawn, which its next offer draws at once.
  is_owed: bool,
}

impl TimeSliceTurn {
  /// Offers `scheduler` the job wanted this frame, as long waited for as the turn has.
  pub(crate) fn offer(&mut self, scheduler: &mut TimeSliceScheduler, job: TimeSliceJob) {
    let job: TimeSliceJob = if std::mem::take(&mut self.is_owed) {
      TimeSliceJob { wait_most: 0, ..job }
    } else {
      job
    };

    self.ticket = Some(scheduler.offer_waited(job, self.waited));
    self.parts_least = job.parts_least;
  }

  /// Draws none of what it took this frame, the frame having no room left for it (`ShadowCulls::claim_slot`): its next
  /// offer is drawn at once, whatever the budget, as owed.
  pub(crate) fn defer(&mut self) {
    self.is_owed = true;
  }

  /// Whether its last grant went undrawn, so its next offer is drawn at once.
  pub(crate) fn is_owed(&self) -> bool {
    self.is_owed
  }

  /// Wants nothing this frame: what it wants next starts its wait afresh.
  pub(crate) fn rest(&mut self) {
    *self = Self::default();
  }

  /// Takes the parts `scheduler` granted of this frame's offer, none where it offered none. Fewer than the job's least
  /// leave it waiting a frame more, so work granted a part at a time keeps the pace its least gives it.
  pub(crate) fn take(&mut self, scheduler: &TimeSliceScheduler) -> u32 {
    // One left from an earlier frame, whose view drew nothing after it offered, is no offer of this one.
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

  /// Counts the offer it took this frame as having drawn `units` (`TimeSliceScheduler::settle`); nothing where it took
  /// none this frame.
  pub(crate) fn settle(&self, scheduler: &mut TimeSliceScheduler, units: f32) {
    if let Some(ticket) = self.taken {
      scheduler.settle(ticket, units);
    }
  }

  /// Frames it has waited.
  #[cfg(test)]
  pub(crate) fn get_waited(&self) -> u32 {
    self.waited
  }
}
