use crate::loop_stepper::LoopStepper;
use crate::state::loop_state::LoopState;

/// Observer of a session, such as a recorder or a replay check, called on the loop thread between ticks.
///
/// It never changes the state, and reports its own failures, such as an unwritable file.
pub trait LoopObserver<S: LoopState>: Send {
  /// Observes the commands `tick` is about to take, in order; called every tick, even without commands.
  fn on_commands(&mut self, tick: u64, commands: &[S::Command]);

  /// Observes the state after a step, at the tick that follows.
  fn on_step(&mut self, stepper: &LoopStepper<S>);

  /// Observes the state after a load, live or replayed, put in place at tick `from`.
  ///
  /// The stepper is at the tick the state was saved at.
  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<S>);

  /// Observes the state where a replay ends, after its last step or load. Everything after it is live.
  fn on_replay_end(&mut self, stepper: &LoopStepper<S>);
}

/// Calls both observers in turn, such as a replay check and a recorder writing the replay again.
impl<S: LoopState, A: LoopObserver<S>, B: LoopObserver<S>> LoopObserver<S> for (A, B) {
  fn on_commands(&mut self, tick: u64, commands: &[S::Command]) {
    self.0.on_commands(tick, commands);
    self.1.on_commands(tick, commands);
  }

  fn on_step(&mut self, stepper: &LoopStepper<S>) {
    self.0.on_step(stepper);
    self.1.on_step(stepper);
  }

  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<S>) {
    self.0.on_restore(from, stepper);
    self.1.on_restore(from, stepper);
  }

  fn on_replay_end(&mut self, stepper: &LoopStepper<S>) {
    self.0.on_replay_end(stepper);
    self.1.on_replay_end(stepper);
  }
}
