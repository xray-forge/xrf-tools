use std::fmt;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;
use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_spans::LoopSpans;

/// Whole game state and the composition root: the loop's only view of gameplay. It routes commands to systems, steps
/// systems in order with their [`crate::LoopSystem::Context`], and publishes frames and events.
pub trait LoopState: Send + 'static {
  /// External change from the player, the console or an agent.
  type Command: Send + 'static;
  /// Frame presentation samples after a tick, shared across threads.
  type Frame: Send + Sync + 'static;
  /// One-off step event presentation must not miss.
  type Event: Send + 'static;
  /// Why a command is refused, in one line, returned to listening senders.
  type Error: fmt::Debug + fmt::Display + Send + 'static;

  /// Timed parts of its step by index, so the loop can show per-system costs without knowing them; none by default.
  const SPANS: &'static [LoopSpan] = &[];

  /// Applies an external change between steps, in arrival order; a refused command leaves the state unchanged.
  fn apply(&mut self, command: Self::Command) -> LoopOutcome<Self::Error>;

  /// Advances every system one tick from `time`, appending events to `events` and timing `SPANS` through `spans`, which
  /// it only passes on; timing changes nothing.
  ///
  /// # Errors
  ///
  /// Returns a system's fault, after which the loop stops.
  fn step(&mut self, time: &LoopTime, events: &mut Vec<Self::Event>, spans: &mut LoopSpans<'_>) -> XrfResult<()>;

  /// Returns the frame presentation reads of the current state.
  fn get_frame(&self) -> Self::Frame;
}
