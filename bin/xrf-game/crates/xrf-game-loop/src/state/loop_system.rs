use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;

/// Part of the game state with its rules, such as movement, objects or A-Life, stepped by the game state in a fixed
/// order. A system owns its state and reaches the rest only through its [`Self::CommandContext`] and
/// [`Self::Context`], handed in with each command and step. Dependencies live in the signature, so the borrow checker
/// proves no two systems write the same data, and tests build the contexts alone.
pub trait LoopSystem {
  /// External change this system takes.
  type Command;

  /// Why a command is refused, which the game state reports as its own; `Infallible` when every command is taken.
  type Error;

  /// Per-command context: references into state it does not own; `()` when it needs none.
  type CommandContext<'a>;

  /// Per-step context: references into state it does not own; `()` when it needs none.
  type Context<'a>;

  /// What the game state hands on after every command and system step, such as objects created or released.
  type Deferred;

  /// Applies an external change between steps with `context`; a refused one changes nothing.
  fn apply(&mut self, command: Self::Command, context: Self::CommandContext<'_>) -> LoopOutcome<Self::Error>;

  /// Advances one tick from `time` with `context`.
  ///
  /// # Errors
  ///
  /// Returns its fault, which stops the loop instead of stepping on half-applied state.
  fn step(&mut self, time: &LoopTime, context: Self::Context<'_>) -> XrfResult<()>;

  /// Takes what the last command or system step deferred.
  fn apply_deferred(&mut self, deferred: &Self::Deferred);
}
