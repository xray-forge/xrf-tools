use std::convert;
use std::time::{Duration, Instant};

use xrf_game_console::Pending;
use xrf_game_loop::GameLoop;

use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// A developer panel's read of the running game: at most one snapshot read in flight, never waited on, and the last
/// report with when it came, so the panel shows that report and its age while the next is asked. A loop that stopped
/// before answering leaves the read lost, which the panel says, and a new game's loop is asked afresh.
pub(crate) struct GamePanelRead<R: GameRead> {
  /// How long after one read is asked the next may be.
  period: Duration,
  /// The answer of the read in flight, none while none is.
  pending: Option<Pending<R::Report>>,
  /// When the last read was asked, none before the first.
  asked: Option<Instant>,
  /// The last report that came.
  report: Option<R::Report>,
  /// When the last report came.
  answered: Option<Instant>,
  /// Whether the last read asked was never answered: its loop stopped first.
  is_lost: bool,
}

impl<R: GameRead> GamePanelRead<R> {
  /// A read asked at most once every `period`, nothing asked yet.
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

  /// Takes the answer of the read in flight where it came, at `now`, answering whether a new report came.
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

  /// Asks `game_loop` for `read` at `now` where none is in flight and its period passed since the last was asked,
  /// answering whether it asked.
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

  /// Asks `game_loop` for `read` at `now` at once, whatever its period says, letting go of the read in flight: what a
  /// panel asks as what it shows changes, which the read in flight no longer answers.
  pub(crate) fn ask(&mut self, game_loop: &GameLoop<GameState>, read: R, now: Instant) {
    // The panel says a lost read as its age, not in words.
    self.pending = Some(read.ask(game_loop, convert::identity, "the game loop stopped before it read"));
    self.asked = Some(now);
  }

  /// Lets go of the read in flight, as its panel shuts: an answer polled only once the panel opens again would be
  /// taken as just come, its age wrong. The last report stays, with when it came.
  pub(crate) fn let_go(&mut self) {
    self.pending = None;
  }

  /// The last report that came, none before the first.
  pub(crate) fn get_report(&self) -> Option<&R::Report> {
    self.report.as_ref()
  }

  /// How long ago, at `now`, the last report came; none before the first.
  pub(crate) fn get_age(&self, now: Instant) -> Option<Duration> {
    self.answered.map(|answered| now.saturating_duration_since(answered))
  }

  /// Whether the last read asked was never answered, as its loop stopped first.
  pub(crate) fn is_lost(&self) -> bool {
    self.is_lost
  }
}
