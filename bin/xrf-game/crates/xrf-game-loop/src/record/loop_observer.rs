use crate::loop_stepper::LoopStepper;
use crate::state::loop_state::LoopState;

/// Observer of a session, called on the loop thread between ticks: recorders log each tick's commands, resulting state
/// and the loads put in place, and replay checks compare them with the recording. It never steers the state, and
/// reports its own failures, such as an unwritable file.
pub trait LoopObserver<S: LoopState>: Send {
  /// Observes the commands `tick` is about to take, in order; called every tick, even with none.
  fn on_commands(&mut self, tick: u64, commands: &[S::Command]);

  /// Observes the state after a step, at the following tick.
  fn on_step(&mut self, stepper: &LoopStepper<S>);

  /// Observes the state a load put in place between ticks at tick `from`, now at the tick it was saved at; called for
  /// a live load and for one a replay takes where its recording did.
  fn on_restore(&mut self, from: u64, stepper: &LoopStepper<S>);
}

/// Two observers of one session, each called in turn: a replay check and a recorder writing the replay again.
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
}
