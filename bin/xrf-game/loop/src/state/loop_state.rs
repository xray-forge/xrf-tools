use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_spans::LoopSpans;

/// The whole of the game's state as the game puts its systems together, and all the loop knows of gameplay: the
/// composition root, which routes each command to the system it is for, steps its systems in its order, handing each its
/// [`crate::LoopSystem::Context`] from the state it holds, and publishes a frame and the events each step told.
pub trait LoopState: Send + 'static {
  /// Every change from outside, from the player, the console or an agent.
  type Command: Send + 'static;
  /// What presentation samples of it after a tick, shared between threads.
  type Frame: Send + Sync + 'static;
  /// What a step tells presentation once, which it must not miss.
  type Event: Send + 'static;

  /// The parts of its step it times, each at its own index, so the loop shows what each of its systems costs a tick
  /// without knowing them; none unless it names some.
  const SPANS: &'static [LoopSpan] = &[];

  /// Takes a change from outside, between two steps, in the order changes arrived.
  fn apply(&mut self, command: Self::Command);

  /// Moves every system on one tick from `time`, appending what it tells presentation to `events` and timing each of
  /// its `SPANS` through `spans`, which it only hands on: whether they are timed changes nothing it does.
  ///
  /// # Errors
  ///
  /// Returns the fault a system met, after which the loop steps no further.
  fn step(&mut self, time: &LoopTime, events: &mut Vec<Self::Event>, spans: &mut LoopSpans<'_>) -> XrfResult<()>;

  /// What presentation reads of it as it stands.
  fn get_frame(&self) -> Self::Frame;
}
