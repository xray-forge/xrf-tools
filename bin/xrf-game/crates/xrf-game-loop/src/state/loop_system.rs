use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;

/// Part of the game state with its rules, such as movement or A-Life, stepped by the game state in a fixed order.
///
/// A system owns its state and reaches the rest only through [`Self::CommandContext`] and [`Self::Context`]. The
/// signature states the dependencies, so the borrow checker proves no two systems write the same data, and tests can
/// build a context alone.
pub trait LoopSystem {
  /// External change this system applies.
  type Command;

  /// Reason a command is refused, which the game state reports; `Infallible` when every command is taken.
  type Error;

  /// References into state it does not own, passed with each command; `()` when it needs none.
  type CommandContext<'a>;

  /// References into state it does not own, passed with each step; `()` when it needs none.
  type Context<'a>;

  /// Changes the game state passes on after every command and system step, such as created or released objects.
  type Deferred;

  /// Applies an external change between steps.
  ///
  /// # Errors
  ///
  /// Returns the reason the change is refused, which then changes nothing.
  fn apply(&mut self, command: Self::Command, context: Self::CommandContext<'_>) -> Result<(), Self::Error>;

  /// Advances one tick from `time`.
  ///
  /// # Errors
  ///
  /// Returns a fault, which stops the loop rather than stepping on half-applied state.
  fn step(&mut self, time: &LoopTime, context: Self::Context<'_>) -> XrfResult<()>;

  /// Applies the changes the last command or system step deferred.
  fn apply_deferred(&mut self, deferred: &Self::Deferred);
}
