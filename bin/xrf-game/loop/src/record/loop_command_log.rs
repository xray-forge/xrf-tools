use std::collections::VecDeque;

use xrf_error::{XrfError, XrfResult};

use crate::record::loop_logged_command::LoopLoggedCommand;

/// A session's commands with the ticks that took them, in order. Since steps read no clock, the start state plus this
/// log determines the outcome, and replaying it reaches the same state. The log ends at the first tick it says nothing
/// about; sessions can run long after the last command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopCommandLog<C> {
  commands: VecDeque<LoopLoggedCommand<C>>,
  end: u64,
}

impl<C> Default for LoopCommandLog<C> {
  fn default() -> Self {
    Self {
      commands: VecDeque::new(),
      end: 0,
    }
  }
}

impl<C> LoopCommandLog<C> {
  /// Records that `tick` took `command`, after all earlier commands; the log then ends after that tick at least.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a tick before the last recorded one.
  pub fn push(&mut self, tick: u64, command: C) -> XrfResult<()> {
    if let Some(last) = self.commands.back()
      && tick < last.tick
    {
      return Err(XrfError::new_invalid_error(format!(
        "a command log notes tick {tick} after tick {}",
        last.tick
      )));
    }

    self.commands.push_back(LoopLoggedCommand { tick, command });
    self.end_at(tick + 1);

    Ok(())
  }

  /// Ends the log at `tick`, where its session stopped, unless it already holds a command at or after it.
  pub fn end_at(&mut self, tick: u64) {
    self.end = self.end.max(tick);
  }

  /// Returns the first tick the log says nothing about.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Returns the number of commands left.
  pub fn len(&self) -> usize {
    self.commands.len()
  }

  pub fn is_empty(&self) -> bool {
    self.commands.is_empty()
  }

  /// Takes the commands for `tick` in order, plus any untaken ones from earlier ticks.
  pub fn take_at(&mut self, tick: u64) -> impl Iterator<Item = C> + '_ {
    std::iter::from_fn(move || {
      if self.commands.front()?.tick > tick {
        return None;
      }

      self.commands.pop_front().map(|logged| logged.command)
    })
  }
}
