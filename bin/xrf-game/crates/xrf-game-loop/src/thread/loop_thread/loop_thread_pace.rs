use crate::snapshot::loop_pace::LoopPace;
use crate::state::loop_state::LoopState;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_thread::LoopThread;

impl<S: LoopState> LoopThread<S> {
  /// Returns whether the loop is still: held, without a step or a command sent past the holds, and its state has begun.
  pub(super) fn is_held(&self) -> bool {
    !self.holds.is_empty() && self.step.is_none() && self.past_holds.is_empty() && self.begun.is_none()
  }

  /// Returns the current pace as the snapshots publish it.
  pub(crate) fn find_pace(&self) -> LoopPace {
    match self.step {
      Some(step) => LoopPace::Stepping {
        until: step.until,
        holds: self.holds.list(),
      },
      None if self.holds.is_empty() => LoopPace::Running,
      None if !self.past_holds.is_empty() => LoopPace::Stepping {
        until: self.get_tick() + 1,
        holds: self.holds.list(),
      },
      None => LoopPace::Paused {
        tick: self.get_tick(),
        holds: self.holds.list(),
      },
    }
  }

  /// Publishes the current pace.
  pub(super) fn publish_pace(&self) {
    self.outlets.snapshots.set_pace(self.find_pace());
  }

  /// Ends the step `reason` started, if any, returning its target tick.
  pub(super) fn end_step(&mut self, reason: LoopPauseReason) -> Option<u64> {
    let step: LoopStep = self.step.filter(|step| step.reason == reason)?;

    self.step = None;

    Some(step.until)
  }
}
