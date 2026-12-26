use std::convert;
use std::time::{Duration, Instant};

use xrf_game_console::Pending;
use xrf_game_loop::GameLoop;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;

/// Repeated read of a developer panel, with its last report. At most one read is pending, and nothing waits for it.
pub struct GamePanelRead<R: GameRead> {
  /// Minimum time between two reads.
  period: Duration,
  /// Answer of the pending read, if any.
  pending: Option<Pending<R::Report>>,
  /// Time of the last request; `None` before the first.
  asked: Option<Instant>,
  /// Last report received.
  report: Option<R::Report>,
  /// Time the last report came.
  answered: Option<Instant>,
  /// Whether the loop stopped before it answered the last read.
  is_lost: bool,
}

impl<R: GameRead> GamePanelRead<R> {
  /// Creates a read requested at most once every `period`.
  pub fn every(period: Duration) -> Self {
    Self {
      period,
      pending: None,
      asked: None,
      report: None,
      answered: None,
      is_lost: false,
    }
  }

  /// Takes the pending answer if it came. Returns whether a new report came.
  pub fn poll(&mut self, now: Instant) -> bool {
    let Some(answer) = self.pending.as_mut().and_then(|pending| pending.try_take(now)) else {
      return false;
    };

    self.pending = None;

    match answer {
      Ok(report) => {
        self.report = Some(report);
        self.answered = Some(now);
        self.is_lost = false;

        true
      }
      Err(_) => {
        self.is_lost = true;

        false
      }
    }
  }

  /// Requests `read` from `game_loop` when none is pending and `period` has passed. Returns whether it was requested.
  pub fn ask_if_due(&mut self, game_loop: &GameLoop<GameState>, read: R, now: Instant) -> bool {
    let is_due: bool = self
      .asked
      .is_none_or(|asked| now.saturating_duration_since(asked) >= self.period);

    if self.pending.is_some() || !is_due {
      return false;
    }

    self.ask(game_loop, read, now);

    true
  }

  /// Requests `read` from `game_loop` at once and drops the pending one, for a panel whose content changed.
  pub fn ask(&mut self, game_loop: &GameLoop<GameState>, read: R, now: Instant) {
    // The panel shows a lost read by its age, not by this text.
    self.pending = Some(read.ask(game_loop, convert::identity, "the game loop stopped before it read"));
    self.asked = Some(now);
  }

  /// Drops the pending read when the panel closes, so a late answer is not taken as fresh. The last report and its time
  /// stay.
  pub fn let_go(&mut self) {
    self.pending = None;
  }

  /// Returns the last report; `None` before the first.
  pub fn get_report(&self) -> Option<&R::Report> {
    self.report.as_ref()
  }

  /// Returns the age of the last report at `now`; `None` before the first.
  pub fn get_age(&self, now: Instant) -> Option<Duration> {
    self.answered.map(|answered| now.saturating_duration_since(answered))
  }

  /// Returns whether the loop stopped before it answered the last read.
  pub fn is_lost(&self) -> bool {
    self.is_lost
  }
}
