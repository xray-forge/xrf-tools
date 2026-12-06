use std::convert;
use std::time::{Duration, Instant};

use xrf_game_console::Pending;
use xrf_game_loop::GameLoop;

use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// Developer panel read of the running game: at most one snapshot in flight, never waited on, plus the last report and
/// when it came. A read lost to a stopped loop is flagged, and a new game loop is asked afresh.
pub(crate) struct GamePanelRead<R: GameRead> {
  /// Minimum time between two asked reads.
  period: Duration,
  /// Answer of the read in flight; `None` while none is.
  pending: Option<Pending<R::Report>>,
  /// When the last read was asked; `None` before the first.
  asked: Option<Instant>,
  /// Last report received.
  report: Option<R::Report>,
  /// When the last report came.
  answered: Option<Instant>,
  /// Whether the last read was never answered because its loop stopped.
  is_lost: bool,
}

impl<R: GameRead> GamePanelRead<R> {
  /// Creates a read asked at most once every `period`.
  pub(crate) fn every(period: Duration) -> Self {
    Self {
      period,
      pending: None,
      asked: None,
      report: None,
      answered: None,
      is_lost: false,
    }
  }

  /// Takes the answer of the read in flight if it came at `now`; returns whether a new report came.
  pub(crate) fn poll(&mut self, now: Instant) -> bool {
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

  /// Asks `game_loop` for `read` when none is in flight and `period` has passed; returns whether it asked.
  pub(crate) fn ask_if_due(&mut self, game_loop: &GameLoop<GameState>, read: R, now: Instant) -> bool {
    let is_due: bool = self
      .asked
      .is_none_or(|asked| now.saturating_duration_since(asked) >= self.period);

    if self.pending.is_some() || !is_due {
      return false;
    }

    self.ask(game_loop, read, now);

    true
  }

  /// Asks `game_loop` for `read` at once, dropping the read in flight. Used when what the panel shows changes.
  pub(crate) fn ask(&mut self, game_loop: &GameLoop<GameState>, read: R, now: Instant) {
    // The panel says a lost read as its age, not in words.
    self.pending = Some(read.ask(game_loop, convert::identity, "the game loop stopped before it read"));
    self.asked = Some(now);
  }

  /// Drops the read in flight when the panel closes, so a late answer is not taken as fresh. The last report and its
  /// time stay.
  pub(crate) fn let_go(&mut self) {
    self.pending = None;
  }

  /// Returns the last report; `None` before the first.
  pub(crate) fn get_report(&self) -> Option<&R::Report> {
    self.report.as_ref()
  }

  /// Returns the age of the last report at `now`; `None` before the first.
  pub(crate) fn get_age(&self, now: Instant) -> Option<Duration> {
    self.answered.map(|answered| now.saturating_duration_since(answered))
  }

  /// Returns whether the last read was never answered because its loop stopped.
  pub(crate) fn is_lost(&self) -> bool {
    self.is_lost
  }
}
