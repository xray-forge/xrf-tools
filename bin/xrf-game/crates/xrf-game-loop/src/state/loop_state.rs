use std::fmt;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::timing::loop_span::LoopSpan;

/// Whole game state and the loop's only view of gameplay.
///
/// It routes commands to its systems, steps each with its [`crate::LoopSystem::Context`], passes on deferred changes,
/// and publishes frames and events.
pub trait LoopState: Send + 'static {
  /// External change from the player, the console or an agent.
  type Command: Send + 'static;
  /// Frame presentation samples after a tick, shared across threads.
  type Frame: Send + Sync + 'static;
  /// One-off step event that presentation must not miss.
  type Event: Send + 'static;
  /// One-line reason a command is refused, returned to senders that listen.
  type Error: fmt::Debug + fmt::Display + Send + 'static;
  /// Name of one system for [`Self::step_system`].
  type System: Copy + Send + Sync + 'static;

  /// Systems in step order; each is timed at its place in this list.
  const SYSTEMS: &'static [Self::System];

  /// Returns the timing span of `system`, also the name of the profiler zone around its step.
  fn get_span(system: Self::System) -> LoopSpan;

  /// Applies an external change between steps, in arrival order.
  ///
  /// # Errors
  ///
  /// Returns the reason the command is refused, which then changes nothing. Its tick still counts it as taken, so
  /// recordings keep it and replays refuse it too.
  fn apply(&mut self, command: Self::Command) -> Result<(), Self::Error>;

  /// Steps `system` one tick from `time`, appending its events to `events`.
  ///
  /// # Errors
  ///
  /// Returns the system's fault, after which the loop stops.
  fn step_system(&mut self, system: Self::System, time: &LoopTime, events: &mut Vec<Self::Event>) -> XrfResult<()>;

  /// Passes changes the last command or system step deferred, such as released objects, to every system.
  ///
  /// The loop calls it after each command and each system step.
  fn apply_deferred(&mut self);

  /// Returns the frame of the current state for presentation.
  fn get_frame(&self) -> Self::Frame;

  /// Returns whether the state is complete; `false` for one its first step completes, such as a world that fills in
  /// then.
  ///
  /// `GameLoop::start` steps such a state once before returning, and faults the loop if it still has not begun.
  fn has_begun(&self) -> bool {
    true
  }

  /// Returns the spans of [`Self::SYSTEMS`] in order.
  fn get_spans() -> Vec<LoopSpan> {
    Self::SYSTEMS.iter().map(|system| Self::get_span(*system)).collect()
  }
}
