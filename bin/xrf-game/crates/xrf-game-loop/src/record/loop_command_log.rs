use xrf_collections::VecDeque;
use xrf_error::{XrfError, XrfResult};

use crate::record::loop_logged_command::LoopLoggedCommand;
use crate::record::loop_logged_source::LoopLoggedSource;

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
    self.push_source(tick, LoopLoggedSource::Logged(command))
  }

  /// Records that `tick` took a command the log does not hold, as `push` does: its replay asks for it by `name` once
  /// the tick is due.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a tick before the last recorded one.
  pub fn push_awaited(&mut self, tick: u64, name: String) -> XrfResult<()> {
    self.push_source(tick, LoopLoggedSource::Awaited(name))
  }

  fn push_source(&mut self, tick: u64, source: LoopLoggedSource<C>) -> XrfResult<()> {
    if let Some(last) = self.commands.back()
      && tick < last.tick
    {
      return Err(XrfError::invalid(format!(
        "a command log notes tick {tick} after tick {}",
        last.tick
      )));
    }

    self.commands.push_back(LoopLoggedCommand { tick, source });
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

  /// Returns the tick of the first command not yet taken, logged or awaited; `None` once all were.
  pub fn get_first_tick(&self) -> Option<u64> {
    self.commands.front().map(|command| command.tick)
  }

  /// Takes the commands for `tick` in order, plus any untaken ones from earlier ticks, up to one the log does not hold
  /// (`take_awaited`).
  pub fn take_at(&mut self, tick: u64) -> impl Iterator<Item = C> + '_ {
    std::iter::from_fn(move || {
      let next: LoopLoggedCommand<C> = self
        .commands
        .pop_front_if(|next| next.tick <= tick && matches!(next.source, LoopLoggedSource::Logged(_)))?;

      match next.source {
        LoopLoggedSource::Logged(command) => Some(command),
        LoopLoggedSource::Awaited(_) => None,
      }
    })
  }

  /// Takes the name of the next command when `tick` takes it and the log does not hold it; `None` otherwise.
  pub fn take_awaited(&mut self, tick: u64) -> Option<String> {
    let next: LoopLoggedCommand<C> = self
      .commands
      .pop_front_if(|next| next.tick <= tick && matches!(next.source, LoopLoggedSource::Awaited(_)))?;

    match next.source {
      LoopLoggedSource::Awaited(name) => Some(name),
      LoopLoggedSource::Logged(_) => None,
    }
  }
}
