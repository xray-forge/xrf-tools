use xrf_collections::VecDeque;
use xrf_error::{XrfError, XrfResult};

use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::record::loop_replay_part::LoopReplayPart;
use crate::state::loop_state::LoopState;

/// A recorded session to replay: its commands by tick, broken into parts where the session loaded a save, each part
/// starting from the load taken there. A load moves the tick back, so ticks repeat across parts and each part's log
/// keeps its own order. The replay takes each load as its part before ends, as the recording did, and ends with the
/// last part.
pub struct LoopReplay<S: LoopState> {
  /// Parts not yet replayed to their end, the one replaying first.
  parts: VecDeque<LoopReplayPart<S>>,
}

impl<S: LoopState> LoopReplay<S> {
  /// Adds the load `restore` the session took between ticks at tick `at`, which ends the part before it there, and the
  /// commands `log` logged after it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a load at a tick before the part before it ends, which holds commands past it.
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

  /// Ends the replay at `tick`, where its session stopped, unless its last part holds a command at or after it.
  pub fn end_at(&mut self, tick: u64) {
    if let Some(last) = self.parts.back_mut() {
      last.log.end_at(tick);
    }
  }

  /// Returns the tick the replay ends at, the last part's end, where live commands play on.
  pub fn get_end(&self) -> u64 {
    self.parts.back().map_or(0, |part| part.log.get_end())
  }

  /// Returns how many loads the replay takes that it has not taken yet.
  pub fn count_restores(&self) -> usize {
    self.parts.iter().filter(|part| part.restore.is_some()).count()
  }

  /// Returns how many commands the replay has not handed out yet, across its parts.
  pub fn count_commands(&self) -> usize {
    self.parts.iter().map(|part| part.log.len()).sum()
  }

  /// Returns the tick the part replaying ends at: its load's tick for a part a load ends, else the replay's end.
  pub fn get_part_end(&self) -> u64 {
    self.parts.front().map_or(0, |part| part.log.get_end())
  }

  /// Returns whether the replay ended at `tick`: its last part is replaying and reached its end.
  pub fn is_ended(&self, tick: u64) -> bool {
    self.parts.len() <= 1 && tick >= self.get_part_end()
  }

  /// Returns whether the replay takes anything by `tick`: a command, logged or awaited, or a load.
  pub fn is_taking_by(&self, tick: u64) -> bool {
    let is_commanding: bool = self
      .parts
      .front()
      .and_then(|part| part.log.get_first_tick())
      .is_some_and(|first| first <= tick);

    is_commanding || (self.parts.len() > 1 && tick >= self.get_part_end())
  }

  /// Takes the commands for `tick` in the part replaying, plus any untaken ones from its earlier ticks, up to one its
  /// log does not hold (`take_awaited`).
  pub fn take_at(&mut self, tick: u64) -> impl Iterator<Item = S::Command> + '_ {
    self
      .parts
      .front_mut()
      .into_iter()
      .flat_map(move |part| part.log.take_at(tick))
  }

  /// Takes the name of the next command in the part replaying when `tick` takes it and its log does not hold it; `None`
  /// otherwise.
  pub fn take_awaited(&mut self, tick: u64) -> Option<String> {
    self.parts.front_mut()?.log.take_awaited(tick)
  }

  /// Takes the load the session took at `tick`, the end of the part replaying, moving on to the part it starts; `None`
  /// before the part's end or in the last part. The loop thread takes each before the tick's commands, as the recording
  /// took it.
  pub fn take_restore(&mut self, tick: u64) -> Option<LoopLoggedRestore<S>> {
    if self.parts.len() <= 1 || tick < self.get_part_end() {
      return None;
    }

    self.parts.pop_front();

    self.parts.front_mut().and_then(|part| part.restore.take())
  }
}

/// A session replayed whole, from its start to the end of `log`, taking no load.
impl<S: LoopState> From<LoopCommandLog<S::Command>> for LoopReplay<S> {
  fn from(log: LoopCommandLog<S::Command>) -> Self {
    Self {
      parts: VecDeque::from([LoopReplayPart { restore: None, log }]),
    }
  }
}
