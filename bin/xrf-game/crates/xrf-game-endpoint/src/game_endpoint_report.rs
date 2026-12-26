use std::time::Instant;

use log::Level;
use xrf_collections::HashMap;
use xrf_game_wire::{GameLaunch, GameRequestKind, GameResponse, GameWaitRequest};

/// Log of a bridge's session under [`GameLaunch::LOG_TARGET`]: when it starts driving and leaves, each request as the
/// game takes it, and each answer with the time it took.
///
/// Requests that change the game (console lines, commands, input, captures, quit, a wait running a line) log at info.
/// Reads, the description and plain waits log at debug, since an agent sends many. A refusal or failure always logs at
/// warn.
#[derive(Debug, Default)]
pub(crate) struct GameEndpointReport {
  /// Requests taken and not yet answered, by id.
  taken: HashMap<String, GameEndpointTaken>,
  /// Whether a bridge sent a request since the start or its last leave.
  is_driven: bool,
}

/// Unanswered request: the level of its log lines, and the time the game took it.
#[derive(Clone, Copy, Debug)]
struct GameEndpointTaken {
  level: Level,
  at: Instant,
}

impl GameEndpointReport {
  /// Characters of a request line that are logged; the whole request still runs.
  const LONGEST_LOGGED: usize = 300;

  /// Logs request `id` of `kind` taken at `now`, and that the bridge starts to drive when it is the first.
  pub(crate) fn take(&mut self, id: &str, kind: &GameRequestKind, now: Instant) {
    let level: Level = Self::get_level(kind);

    self.drive();
    log::log!(
      target: GameLaunch::LOG_TARGET,
      level,
      "Bridge request {id}: {}",
      Self::describe(kind)
    );
    self.taken.insert(id.to_owned(), GameEndpointTaken { level, at: now });
  }

  /// Records line `id`, taken at `now`, that is no request this game reads, so that its refusal logs like any other.
  /// The line itself was logged when read.
  pub(crate) fn take_unreadable(&mut self, id: &str, now: Instant) {
    self.drive();
    self.taken.insert(
      id.to_owned(),
      GameEndpointTaken {
        level: Level::Warn,
        at: now,
      },
    );
  }

  /// Logs that the bridge starts to drive, unless it already does.
  fn drive(&mut self) {
    if !self.is_driven {
      self.is_driven = true;
      log::info!(target: GameLaunch::LOG_TARGET, "The bridge drives the game");
    }
  }

  /// Logs `response` sent at `now`: at its request's level with the time taken, or at warn with the error.
  pub(crate) fn answer(&mut self, response: &GameResponse, now: Instant) {
    let id: &str = &response.id;
    let Some(taken) = self.taken.remove(id) else {
      log::debug!(target: GameLaunch::LOG_TARGET, "Bridge request {id} answered, no longer awaited");

      return;
    };
    let took: String = xrf_units::format_duration(now.saturating_duration_since(taken.at));

    match &response.error {
      Some(error) if !response.ok => {
        log::warn!(target: GameLaunch::LOG_TARGET, "Bridge request {id} refused after {took}: {error}");
      }
      _ => log::log!(target: GameLaunch::LOG_TARGET, taken.level, "Bridge request {id} answered in {took}"),
    }
  }

  /// Logs the bridge leaving, forgetting the requests it left unanswered.
  pub(crate) fn leave(&mut self) {
    log::info!(
      target: GameLaunch::LOG_TARGET,
      "The bridge left: {} unanswered requests are dropped and its held input let go",
      self.taken.len()
    );
    self.taken.clear();
    self.is_driven = false;
  }

  /// Returns the number of requests not answered yet.
  #[cfg(test)]
  pub(crate) fn count_taken(&self) -> usize {
    self.taken.len()
  }

  /// Returns the log level of `kind`'s lines.
  pub(crate) fn get_level(kind: &GameRequestKind) -> Level {
    match kind {
      GameRequestKind::Read { .. }
      | GameRequestKind::Describe
      | GameRequestKind::Wait(GameWaitRequest { console: None, .. }) => Level::Debug,
      GameRequestKind::Wait(_)
      | GameRequestKind::Command { .. }
      | GameRequestKind::Input { .. }
      | GameRequestKind::Console { .. }
      | GameRequestKind::Capture { .. }
      | GameRequestKind::Quit => Level::Info,
    }
  }

  /// Describes `kind` as the line the bridge sent, cut at [`Self::LONGEST_LOGGED`] characters.
  pub(crate) fn describe(kind: &GameRequestKind) -> String {
    let line: String = serde_json::to_string(kind).unwrap_or_else(|error| format!("unwritable request: {error}"));
    let mut described: String = line.chars().take(Self::LONGEST_LOGGED).collect();

    if described.len() < line.len() {
      described.push_str(" ...");
    }

    described
  }
}
