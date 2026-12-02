use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;

/// Part of the game state with its rules, such as movement, objects or A-Life, stepped by the game state in a fixed
/// order. A system owns its state and reaches the rest only through its [`Self::Context`], handed in each step.
/// Dependencies live in the signature, so the borrow checker proves no two systems write the same data, and tests build
/// the context alone.
pub trait LoopSystem {
  /// External change this system takes.
  type Command;

  /// Why a command is refused, which the game state reports as its own; `Infallible` when every command is taken.
  type Error;

  /// Per-step context: references into state it does not own; `()` when it needs none.
  type Context<'a>;

  /// Applies an external change between steps; a refused one changes nothing.
  fn apply(&mut self, command: Self::Command) -> LoopOutcome<Self::Error>;

  /// Advances one tick from `time` with `context`.
  ///
  /// # Errors
  ///
  /// Returns its fault, which stops the loop instead of stepping on half-applied state.
  fn step(&mut self, time: &LoopTime, context: Self::Context<'_>) -> XrfResult<()>;
}
