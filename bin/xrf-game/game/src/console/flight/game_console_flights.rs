use std::collections::VecDeque;
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};

use crate::console::flight::game_console_answered::GameConsoleAnswered;
use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_flight::GameConsoleFlight;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// Console lines run but not yet shown, in entry order. A line shows once it and every earlier line are answered; agent
/// lines also get their answer as soon as it comes. `settle` polls each reply once, and a reply past its deadline is
/// answered as missing.
#[derive(Debug, Default)]
pub(crate) struct GameConsoleFlights {
  flights: VecDeque<GameConsoleFlight>,
  /// Next ticket.
  next: u64,
  /// Untaken agent answers.
  answered: Vec<GameConsoleAnswered>,
  /// Untaken lines ready for the drawer.
  shown: Vec<GameConsoleShown>,
}

impl GameConsoleFlights {
  /// Log target of run lines, at debug.
  pub(crate) const LINE_TARGET: &'static str = "xrf_game::console::line";

  /// Maximum logged line length in characters; the line still runs whole.
  const LONGEST_LOGGED: usize = 1_000;

  /// Answer wait before a line is answered as missing, so a hung game never blocks later lines. Shorter than the
  /// bridge's wait, so agents get this answer.
  pub(crate) const ANSWER_DEADLINE: Duration = Duration::from_secs(20);

  /// Keeps line `text` entered by `asker` at `now` with `reply`, returning its ticket, and logs it once. Late replies
  /// are given up at [`Self::ANSWER_DEADLINE`]; ready ones settle at once.
  pub(crate) fn begin(
    &mut self,
    text: &str,
    reply: ConsoleReply,
    asker: GameConsoleAsker,
    now: Instant,
  ) -> GameConsoleTicket {
    let logged: String = text.chars().take(Self::LONGEST_LOGGED).collect();
    let cut: &str = if logged.len() < text.len() { " ..." } else { "" };

    log::debug!(target: Self::LINE_TARGET, "Console line from {}: {logged}{cut}", asker.get_name());

    let ticket: GameConsoleTicket = GameConsoleTicket(self.next);
    let reply: ConsoleReply = match reply {
      ConsoleReply::Later(pending) => ConsoleReply::Later(pending.until(
        now + Self::ANSWER_DEADLINE,
        format!(
          "No answer came in {} s: the game did not answer the line",
          Self::ANSWER_DEADLINE.as_secs()
        ),
      )),
      answered @ ConsoleReply::Now(_) => answered,
    };

    self.next += 1;
    self.flights.push_back(GameConsoleFlight {
      ticket,
      text: text.to_owned(),
      asker,
      reply,
      is_handed: false,
    });
    self.settle(now);

    ticket
  }

  /// Polls pending replies at `now`, handing over agent answers and readying answered lines in order; expired replies
  /// are answered as missing.
  pub(crate) fn settle(&mut self, now: Instant) {
    for flight in &mut self.flights {
      let answer: Option<&ConsoleAnswer> = flight.reply.try_answer(now);

      if let Some(answer) = answer
        && flight.asker == GameConsoleAsker::Agent
        && !flight.is_handed
      {
        self.answered.push(GameConsoleAnswered {
          ticket: flight.ticket,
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
          asker: flight.asker,
          answer,
        });
      }
    }
  }

  /// Takes lines readied since the last take, in entry order.
  pub(crate) fn take_shown(&mut self) -> Vec<GameConsoleShown> {
    std::mem::take(&mut self.shown)
  }

  /// Takes the answer of agent line `ticket`, once it came.
  pub(crate) fn take_answer(&mut self, ticket: GameConsoleTicket) -> Option<ConsoleAnswer> {
    let index: usize = self.answered.iter().position(|answered| answered.ticket == ticket)?;

    Some(self.answered.swap_remove(index).answer)
  }

  /// Forgets agent line `ticket`, dropping its answer now or when it comes. The line still shows in the drawer.
  pub(crate) fn forget_answer(&mut self, ticket: GameConsoleTicket) {
    self.answered.retain(|answered| answered.ticket != ticket);

    for flight in &mut self.flights {
      if flight.ticket == ticket {
        flight.is_handed = true;
      }
    }
  }

  /// Returns the number of untaken agent answers.
  #[cfg(test)]
  pub(crate) fn count_answered(&self) -> usize {
    self.answered.len()
  }
}
