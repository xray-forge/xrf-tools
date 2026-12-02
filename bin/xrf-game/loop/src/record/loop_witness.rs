use crate::loop_stepper::LoopStepper;
use crate::state::loop_state::LoopState;

/// Observer of a session, called on the loop thread between ticks: recorders log each tick's commands and resulting
/// state, and replay checks compare them with the recording. It never steers the state, and reports its own failures,
/// such as an unwritable file.
pub trait LoopWitness<S: LoopState>: Send {
  /// Observes the commands `tick` is about to take, in order; called every tick, even with none.
  fn see_commands(&mut self, tick: u64, commands: &[S::Command]);

  /// Observes the state after a step, at the following tick.
  fn see_step(&mut self, stepper: &LoopStepper<S>);
}
