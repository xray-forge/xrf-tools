use crate::snapshot::loop_pace::LoopPace;
use crate::state::loop_state::LoopState;
use crate::thread::loop_control::LoopControl;
use crate::thread::loop_pace_taken::LoopPaceTaken;
use crate::thread::loop_pause_reason::LoopPauseReason;
use crate::thread::loop_sent_command::LoopSentCommand;
use crate::thread::loop_step::LoopStep;
use crate::thread::loop_step_taken::LoopStepTaken;
use crate::thread::loop_thread::LoopThread;

impl<S: LoopState> LoopThread<S> {
  /// Takes one control and wakes the reader.
  ///
  /// The pace is published before the reply. The wake is explicit because a held loop publishes no frame that would
  /// wake it.
  pub(super) fn take(&mut self, control: LoopControl<S>) {
    xrf_profiler::scope!("loop control");

    match control {
      // The sender of each may have stopped listening.
      LoopControl::Pause { reason, reply } => {
        let _ = reply.send(self.pause(reason));
      }
      LoopControl::Resume { reason, reply } => {
        let _ = reply.send(self.resume(reason));
      }
      LoopControl::Step { reason, ticks, reply } => {
        let _ = reply.send(self.start_step(reason, ticks));
      }
      LoopControl::Snapshot(read) => read(&self.stepper),
      LoopControl::Subscribe(mut refresh) => {
        if refresh(&self.stepper) {
          self.subscriptions.push(refresh);
        }
      }
      LoopControl::Restore { tick, load } => self.restore(tick, load),
      LoopControl::SendPastHolds(sent) => self.push_past_holds(sent),
      LoopControl::Supply(sent) => self.supply(sent),
    }

    self.outlets.wake();
  }

  /// Holds the loop for `reason`, ending the step it started.
  fn pause(&mut self, reason: LoopPauseReason) -> LoopPaceTaken {
    let tick: u64 = self.get_tick();
    let was_held: bool = self.is_held();
    let is_new: bool = self.holds.hold(reason);
    let ended_step: Option<u64> = self.end_step(reason);

    match ended_step {
      Some(until) => log::info!("Game loop paused at tick {tick} by {reason}, its step to tick {until} stopped"),
      None if is_new && !was_held && self.step.is_none() => {
        log::info!("Game loop paused at tick {tick} by {reason}");
      }
      None if is_new => log::info!("Game loop held at tick {tick} by {reason} too"),
      None => {}
    }

    self.publish_pace_taken(ended_step)
  }

  /// Releases the hold of `reason`, ending the step it started.
  fn resume(&mut self, reason: LoopPauseReason) -> LoopPaceTaken {
    let tick: u64 = self.get_tick();
    let was_held: bool = self.is_held();

    if self.holds.release(reason) {
      log::info!("Game loop let go by {reason} at tick {tick}");
    }

    let ended_step: Option<u64> = self.end_step(reason);

    if was_held && !self.is_held() {
      log::info!("Game loop resumed at tick {tick}");
      self.restart_clock();
    }

    self.publish_pace_taken(ended_step)
  }

  /// Starts a step of `ticks` ticks asked by `reason`, replacing a running one.
  fn start_step(&mut self, reason: LoopPauseReason, ticks: u64) -> LoopStepTaken {
    let from: u64 = self.get_tick();
    let until: u64 = from.saturating_add(ticks.max(1));
    let was_held: bool = self.is_held();

    self.holds.hold(reason);
    self.step = Some(LoopStep { until, reason });

    if was_held {
      self.restart_clock();
    }

    log::info!("Game loop steps from tick {from} to {until}, asked by {reason}");
    self.publish_pace();

    LoopStepTaken { from, until }
  }

  /// Gives the next tick `sent`, which a held loop ticks once for.
  fn push_past_holds(&mut self, sent: LoopSentCommand<S>) {
    if self.is_held() {
      self.restart_clock();
    }

    self.past_holds.push(sent);
    self.publish_pace();
  }

  /// Gives the replay the command it waits for. One it does not wait for is dropped, and its sender gets no reply.
  fn supply(&mut self, sent: LoopSentCommand<S>) {
    if !self.is_awaiting {
      return;
    }

    self.commands.push(sent);
    self.is_awaiting = false;
    self.outlets.snapshots.set_awaited(None);
    self.restart_clock();
  }

  /// Publishes the current pace and returns it with the step a control ended.
  fn publish_pace_taken(&self, ended_step: Option<u64>) -> LoopPaceTaken {
    let pace: LoopPace = self.find_pace();

    self.outlets.snapshots.set_pace(pace.clone());

    LoopPaceTaken { pace, ended_step }
  }
}
