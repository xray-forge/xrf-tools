use std::task::Poll;
use std::time::{Duration, Instant};

use xrf_collections::VecDeque;
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_server::GameFollowedLine;

use crate::console::flight::game_console_answered::GameConsoleAnswered;
use crate::console::flight::game_console_flight::GameConsoleFlight;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;

/// Console lines that ran but are not shown yet, in entry order.
///
/// A line shows once it and every earlier line are answered; an agent's line also gets its answer as soon as it comes.
/// A line answered before the loop took its command is followed separately and holds no other line back. If the loop
/// refuses the command, the line shows again with a failed answer.
#[derive(Debug, Default)]
pub struct GameConsoleFlights {
  flights: VecDeque<GameConsoleFlight>,
  /// Id of the next request.
  next: u64,
  /// Agent answers not taken yet.
  answered: Vec<GameConsoleAnswered>,
  /// Lines ready for the drawer.
  shown: Vec<GameConsoleShown>,
  /// Answered lines whose command the loop has yet to take.
  followed: Vec<GameConsoleFollowed>,
}

/// Line followed past its answer.
#[derive(Debug)]
struct GameConsoleFollowed {
  line: GameFollowedLine,
  source: GameConsoleSource,
}

impl GameConsoleFlights {
  /// Log target of run lines, at debug level. The name is fixed because the bridge's log wait filters line echoes by
  /// it.
  pub const LINE_TARGET: &'static str = "xrf_game::console::line";

  /// Longest logged part of a line, in characters; the line still runs whole.
  const LONGEST_LOGGED: usize = 1_000;

  /// Longest wait for an answer, so a hung game never blocks later lines.
  ///
  /// It is shorter than the bridge's own wait, so agents receive the failed answer.
  pub(crate) const ANSWER_DEADLINE: Duration = Duration::from_secs(20);

  /// Adds the line `text` entered by `source` at `now` with its `reply`, logs it and returns its request id.
  ///
  /// The reply is given up after `Self::ANSWER_DEADLINE`.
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

  /// Returns `reply` with the answer deadline applied, counted from `now`, after which the line fails.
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

  /// Follows `line` until the loop takes or refuses its command. An agent is not answered again.
  pub(crate) fn follow(&mut self, line: GameFollowedLine, source: GameConsoleSource) {
    self.followed.push(GameConsoleFollowed { line, source });
  }

  /// Polls the replies at `now`: passes on agent answers, then readies answered lines in order, then refused followed
  /// lines.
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

  /// Takes the lines readied since the last call, in entry order.
  pub(crate) fn take_shown(&mut self) -> Vec<GameConsoleShown> {
    std::mem::take(&mut self.shown)
  }

  /// Takes the answer to agent line `request_id` once it has come.
  pub fn take_answer(&mut self, request_id: GameConsoleRequestId) -> Option<ConsoleAnswer> {
    let index: usize = self
      .answered
      .iter()
      .position(|answered| answered.request_id == request_id)?;

    Some(self.answered.swap_remove(index).answer)
  }

  /// Drops the answer to agent line `request_id`, now or when it comes. The line still shows in the drawer.
  pub fn forget_answer(&mut self, request_id: GameConsoleRequestId) {
    self.answered.retain(|answered| answered.request_id != request_id);

    for flight in &mut self.flights {
      if flight.request_id == request_id {
        flight.is_handed = true;
      }
    }
  }

  #[cfg(any(test, feature = "fixtures"))]
  pub fn count_answered(&self) -> usize {
    self.answered.len()
  }

  #[cfg(test)]
  pub(crate) fn count_followed(&self) -> usize {
    self.followed.len()
  }
}
