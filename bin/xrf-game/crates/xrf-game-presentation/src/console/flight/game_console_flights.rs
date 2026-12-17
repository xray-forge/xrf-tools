use std::collections::VecDeque;
use std::task::Poll;
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_server::GameFollowedLine;

use crate::console::flight::game_console_answered::GameConsoleAnswered;
use crate::console::flight::game_console_flight::GameConsoleFlight;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;

/// Console lines run but not yet shown, in entry order. A line shows once it and every earlier line are answered; agent
/// lines also get their answer as soon as it comes. `settle` polls each reply once, and a reply past its deadline is
/// answered as missing. Lines answered before the loop took their command are followed beside them, holding no line
/// back: a refusal shows as the line again with its failed answer.
#[derive(Debug, Default)]
pub struct GameConsoleFlights {
  flights: VecDeque<GameConsoleFlight>,
  /// Next request id.
  next: u64,
  /// Untaken agent answers.
  answered: Vec<GameConsoleAnswered>,
  /// Untaken lines ready for the drawer.
  shown: Vec<GameConsoleShown>,
  /// Lines answered whose command the loop has yet to take.
  followed: Vec<GameConsoleFollowed>,
}

/// Line followed past its answer, with its source.
#[derive(Debug)]
struct GameConsoleFollowed {
  line: GameFollowedLine,
  source: GameConsoleSource,
}

impl GameConsoleFlights {
  /// Log target of run lines, at debug: a fixed name, not this module's path, as the bridge's log wait leaves out
  /// a line's own echo by it.
  pub const LINE_TARGET: &'static str = "xrf_game::console::line";

  /// Maximum logged line length in characters; the line still runs whole.
  const LONGEST_LOGGED: usize = 1_000;

  /// Answer wait before a line is answered as missing, so a hung game never blocks later lines. Shorter than the
  /// bridge's wait, so agents get this answer.
  pub(crate) const ANSWER_DEADLINE: Duration = Duration::from_secs(20);

  /// Keeps line `text` entered by `source` at `now` with `reply`, returning its request id, and logs it once. Late
  /// replies are given up at the answer deadline, 20 seconds on; ready ones settle at once.
  pub fn begin(
    &mut self,
    text: &str,
    reply: ConsoleReply,
    source: GameConsoleSource,
    now: Instant,
  ) -> GameConsoleRequestId {
    let logged: String = text.chars().take(Self::LONGEST_LOGGED).collect();
    let cut: &str = if logged.len() < text.len() { " ..." } else { "" };

    log::debug!(target: Self::LINE_TARGET, "Console line from {}: {logged}{cut}", source.get_name());

    let request_id: GameConsoleRequestId = GameConsoleRequestId(self.next);
    let reply: ConsoleReply = Self::with_deadline(reply, now);

    self.next += 1;
    self.flights.push_back(GameConsoleFlight {
      request_id,
      text: text.to_owned(),
      source,
      reply,
      is_handed: false,
    });
    self.settle(now);

    request_id
  }

  /// Returns `reply` of a line entered at `now`, a later one given up at the answer deadline, 20 seconds on, as
  /// missing; a run with no window bounds its lines' answers by it too.
  pub fn with_deadline(reply: ConsoleReply, now: Instant) -> ConsoleReply {
    match reply {
      ConsoleReply::Later(pending) => ConsoleReply::Later(pending.until(
        now + Self::ANSWER_DEADLINE,
        format!(
          "No answer came in {} s: the game did not answer the line",
          Self::ANSWER_DEADLINE.as_secs()
        ),
      )),
      answered @ ConsoleReply::Now(_) => answered,
    }
  }

  /// Follows `line` of `source` from the next settle until its command is taken or refused; an agent is not answered
  /// again.
  pub(crate) fn follow(&mut self, line: GameFollowedLine, source: GameConsoleSource) {
    self.followed.push(GameConsoleFollowed { line, source });
  }

  /// Polls pending replies at `now`, handing over agent answers and readying answered lines in order, then the refusals
  /// of lines followed; expired replies are answered as missing.
  pub fn settle(&mut self, now: Instant) {
    for flight in &mut self.flights {
      let answer: Option<&ConsoleAnswer> = flight.reply.try_answer(now);

      if let Some(answer) = answer
        && flight.source == GameConsoleSource::Agent
        && !flight.is_handed
      {
        self.answered.push(GameConsoleAnswered {
          request_id: flight.request_id,
          answer: answer.clone(),
        });
        flight.is_handed = true;
      }
    }

    while let Some(flight) = self
      .flights
      .pop_front_if(|flight| matches!(flight.reply, ConsoleReply::Now(_)))
    {
      if let ConsoleReply::Now(answer) = flight.reply {
        self.shown.push(GameConsoleShown {
          text: flight.text,
          source: flight.source,
          answer,
        });
      }
    }

    self.followed.retain_mut(|followed| match followed.line.poll(now) {
      Poll::Pending => true,
      Poll::Ready(refusal) => {
        self.shown.extend(refusal.map(|answer| GameConsoleShown {
          text: String::from(followed.line.get_text()),
          source: followed.source,
          answer,
        }));

        false
      }
    });
  }

  /// Takes lines readied since the last take, in entry order.
  pub(crate) fn take_shown(&mut self) -> Vec<GameConsoleShown> {
    std::mem::take(&mut self.shown)
  }

  /// Takes the answer of agent line `request_id`, once it came.
  pub fn take_answer(&mut self, request_id: GameConsoleRequestId) -> Option<ConsoleAnswer> {
    let index: usize = self
      .answered
      .iter()
      .position(|answered| answered.request_id == request_id)?;

    Some(self.answered.swap_remove(index).answer)
  }

  /// Forgets agent line `request_id`, dropping its answer now or when it comes. The line still shows in the drawer.
  pub fn forget_answer(&mut self, request_id: GameConsoleRequestId) {
    self.answered.retain(|answered| answered.request_id != request_id);

    for flight in &mut self.flights {
      if flight.request_id == request_id {
        flight.is_handed = true;
      }
    }
  }

  /// Returns the number of untaken agent answers.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn count_answered(&self) -> usize {
    self.answered.len()
  }

  /// Returns the number of lines followed, whose command the loop has yet to take.
  #[cfg(test)]
  pub(crate) fn count_followed(&self) -> usize {
    self.followed.len()
  }
}
