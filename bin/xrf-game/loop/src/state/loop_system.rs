use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;

/// One part of the game's state and the rules that move it (movement, the objects, ALife), stepped by the game's state
/// in a fixed order.
///
/// A system owns its state and reaches nothing else by itself: what it needs of the rest of the game (the object
/// registry's tables, another system's published values, where it tells its events, the hook registry) is its
/// [`Self::Context`], which the game's state hands it each step. The dependencies are in its signature, never looked
/// up, so the borrow checker proves two systems never write the same data, and a system is tested by building its
/// context alone.
pub trait LoopSystem {
  /// A change from outside this system takes.
  type Command;

  /// Why it refuses a command, which the game's state says as its own; `Infallible` for a system that takes every one.
  type Refusal;

  /// What the game's state hands it each step: references into state it does not own, `()` for a system that needs
  /// none.
  type Context<'a>;

  /// Takes a change from outside, between two steps, answering whether it took it; a refused one changes nothing.
  fn apply(&mut self, command: Self::Command) -> LoopOutcome<Self::Refusal>;

  /// Moves on one tick from `time`, with what `context` hands it.
  ///
  /// # Errors
  ///
  /// Returns the fault it met, which stops the loop rather than stepping on half applied.
  fn step(&mut self, time: &LoopTime, context: Self::Context<'_>) -> XrfResult<()>;
}
