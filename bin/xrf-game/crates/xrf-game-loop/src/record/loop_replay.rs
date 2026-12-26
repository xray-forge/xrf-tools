use xrf_collections::VecDeque;
use xrf_error::{XrfError, XrfResult};

use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::record::loop_replay_part::LoopReplayPart;
use crate::state::loop_state::LoopState;

/// Recorded session to replay, split into parts at each load the session took.
///
/// A load moves the tick back, so ticks repeat across parts and each part has a separate log. The replay takes a load
/// when the part before it ends, and ends with the last part.
pub struct LoopReplay<S: LoopState> {
  /// Parts left to replay; the first is being replayed.
  parts: VecDeque<LoopReplayPart<S>>,
}

impl<S: LoopState> LoopReplay<S> {
  /// Appends a part: the load `restore` taken at tick `at`, which ends the previous part, and the commands in `log`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the previous part holds commands past `at`.
  pub fn then(&mut self, at: u64, restore: LoopLoggedRestore<S>, log: LoopCommandLog<S::Command>) -> XrfResult<()> {
    if let Some(last) = self.parts.back_mut() {
      if last.log.get_end() > at {
        return Err(XrfError::invalid(format!(
          "a replay notes a load at tick {at} before the commands it ends, to tick {}",
          last.log.get_end()
        )));
      }

      last.log.end_at(at);
    }

    self.parts.push_back(LoopReplayPart {
      restore: Some(restore),
      log,
    });

    Ok(())
  }

  /// Ends the replay at `tick`, where its session stopped, unless its last part already ends later.
  pub fn end_at(&mut self, tick: u64) {
    if let Some(last) = self.parts.back_mut() {
      last.log.end_at(tick);
    }
  }

  /// Returns the tick the last part ends at, after which live commands are taken.
  pub fn get_end(&self) -> u64 {
    self.parts.back().map_or(0, |part| part.log.get_end())
  }

  /// Returns the number of loads left to take.
  pub fn count_restores(&self) -> usize {
    self.parts.iter().filter(|part| part.restore.is_some()).count()
  }

  /// Returns the number of commands left to take across all parts.
  pub fn count_commands(&self) -> usize {
    self.parts.iter().map(|part| part.log.len()).sum()
  }

  /// Returns the end tick of the part being replayed, where the next load or the replay's end is.
  pub fn get_part_end(&self) -> u64 {
    self.parts.front().map_or(0, |part| part.log.get_end())
  }

  /// Returns whether the replay is in its last part and `tick` reached its end.
  pub fn is_ended(&self, tick: u64) -> bool {
    self.parts.len() <= 1 && tick >= self.get_part_end()
  }

  /// Returns whether the replay takes a command, logged or awaited, or a load by `tick`.
  pub fn is_taking_by(&self, tick: u64) -> bool {
    let is_commanding: bool = self
      .parts
      .front()
      .and_then(|part| part.log.get_first_tick())
      .is_some_and(|first| first <= tick);

    is_commanding || (self.parts.len() > 1 && tick >= self.get_part_end())
  }

  /// Takes the current part's logged commands up to `tick` in order, stopping at an awaited one (`take_awaited`).
  pub fn take_at(&mut self, tick: u64) -> impl Iterator<Item = S::Command> + '_ {
    self
      .parts
      .front_mut()
      .into_iter()
      .flat_map(move |part| part.log.take_at(tick))
  }

  /// Takes the name of the current part's next command when it is awaited and due by `tick`; `None` otherwise.
  pub fn take_awaited(&mut self, tick: u64) -> Option<String> {
    self.parts.front_mut()?.log.take_awaited(tick)
  }

  /// Takes the load at the end of the current part and moves on to the part it starts.
  ///
  /// Returns `None` before the part's end or in the last part. The load comes before the tick's commands, as when
  /// recorded.
  pub fn take_restore(&mut self, tick: u64) -> Option<LoopLoggedRestore<S>> {
    if self.parts.len() <= 1 || tick < self.get_part_end() {
      return None;
    }

    self.parts.pop_front();

    self.parts.front_mut().and_then(|part| part.restore.take())
  }
}

/// Creates a replay of a session that took no load.
impl<S: LoopState> From<LoopCommandLog<S::Command>> for LoopReplay<S> {
  fn from(log: LoopCommandLog<S::Command>) -> Self {
    Self {
      parts: VecDeque::from([LoopReplayPart { restore: None, log }]),
    }
  }
}
