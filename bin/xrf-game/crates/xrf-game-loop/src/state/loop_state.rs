use std::fmt;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;
use crate::timing::loop_span::LoopSpan;

/// Whole game state and the composition root: the loop's only view of gameplay. It routes commands to systems, steps
/// each of its systems with their [`crate::LoopSystem::Context`] when the loop asks, hands on what each deferred, and
/// publishes frames and events.
pub trait LoopState: Send + 'static {
  /// External change from the player, the console or an agent.
  type Command: Send + 'static;
  /// Frame presentation samples after a tick, shared across threads.
  type Frame: Send + Sync + 'static;
  /// One-off step event presentation must not miss.
  type Event: Send + 'static;
  /// Why a command is refused, in one line, returned to listening senders.
  type Error: fmt::Debug + fmt::Display + Send + 'static;
  /// Names one of its systems for [`Self::step_system`].
  type System: Copy + Send + Sync + 'static;

  /// Its systems in step order, each timed at its place in this list.
  const SYSTEMS: &'static [Self::System];

  /// Returns the span the loop times `system` as and the profiler zone it opens around its step, the one place its
  /// name is written.
  fn get_span(system: Self::System) -> LoopSpan;

  /// Applies an external change between steps, in arrival order; a refused command leaves the state unchanged.
  fn apply(&mut self, command: Self::Command) -> LoopOutcome<Self::Error>;

  /// Advances `system` one tick from `time`, appending events to `events`.
  ///
  /// # Errors
  ///
  /// Returns the system's fault, after which the loop stops.
  fn step_system(&mut self, system: Self::System, time: &LoopTime, events: &mut Vec<Self::Event>) -> XrfResult<()>;

  /// Hands every system what the last command or system step deferred, such as objects released; the loop calls it
  /// after each.
  fn apply_deferred(&mut self);

  /// Returns the frame presentation reads of the current state.
  fn get_frame(&self) -> Self::Frame;

  /// Returns whether the state is whole as it stands, as Unreal's `HasBegunPlay`: false for one its first step
  /// completes, such as a game whose world fills in at that step. `GameLoop::start` steps a state that has not begun
  /// until it has before returning, publishing no frame of it before, so no caller reads, holds or commands it
  /// unfinished; true unless a state says otherwise.
  fn has_begun(&self) -> bool {
    true
  }

  /// Returns the spans of [`Self::SYSTEMS`] in order.
  fn get_spans() -> Vec<LoopSpan> {
    Self::SYSTEMS.iter().map(|system| Self::get_span(*system)).collect()
  }
}
