use std::collections::VecDeque;
use std::time::{Duration, Instant};

use xrf_game_console::{ConsoleAnswer, ConsoleReply};

use crate::console::flight::game_console_answered::GameConsoleAnswered;
use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_flight::GameConsoleFlight;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_ticket::GameConsoleTicket;

/// The console lines run and not yet shown, in the order they were entered, each answered at once or later. A line is
/// shown, echoed with its answer, once it and every line before it are answered, so a quick line typed after a slow one
/// waits behind it; an agent's line is also handed its own answer as soon as that comes, whatever waits before it.
///
/// Nothing here waits: `settle` polls each reply once. A reply that can never come, or has not come by its deadline,
/// answers that it did not, so no line holds the ones after it for good.
#[derive(Debug, Default)]
pub(crate) struct GameConsoleFlights {
  flights: VecDeque<GameConsoleFlight>,
  /// The ticket the next line is given.
  next: u64,
  /// Agents' answers not yet taken.
  answered: Vec<GameConsoleAnswered>,
  /// The lines ready for the drawer with their answers, not yet taken.
  shown: Vec<GameConsoleShown>,
}

impl GameConsoleFlights {
  /// The target each line run is logged under, at debug, so a log read between two marks tells what was typed.
  pub(crate) const LINE_TARGET: &'static str = "xrf_game::console::line";

  /// The most characters of a line the log keeps; the rest is cut, the line run whole.
  const LONGEST_LOGGED: usize = 1_000;

  /// How long a line's answer is awaited before the line is answered that none came, so a game that hangs without
  /// stopping never holds the lines after it for good. Short of the bridge's own wait for an agent's line, so the agent
  /// hears this answer rather than the bridge giving up.
  pub(crate) const ANSWER_DEADLINE: Duration = Duration::from_secs(20);

  /// Keeps the line `text`, which `asker` entered at `now` and `reply` answers, answering its ticket, and logs it once
  /// as run, with who ran it; a reply that comes later is given up at [`Self::ANSWER_DEADLINE`]; what is answered by
  /// now is settled at once.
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

  /// Polls every reply still awaited at `now`: hands each agent's answer over as it comes, and readies for the drawer
  /// the lines answered from the first on, each with its answer; a reply past its deadline is answered that none came.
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

  /// The lines readied for the drawer since the last take, each with its answer, in the order entered.
  pub(crate) fn take_shown(&mut self) -> Vec<GameConsoleShown> {
    std::mem::take(&mut self.shown)
  }

  /// The answer of the agent's line `ticket`, once it came; none before, and none after it was taken.
  #[cfg(any(feature = "mcp", test))]
  pub(crate) fn take_answer(&mut self, ticket: GameConsoleTicket) -> Option<ConsoleAnswer> {
    let index: usize = self.answered.iter().position(|answered| answered.ticket == ticket)?;

    Some(self.answered.swap_remove(index).answer)
  }

  /// Forgets the agent's line `ticket`, whose answer nobody will take: its answer is dropped if it came, and never kept
  /// if it comes later, so no answer waits for good. The line is still shown in the drawer in its turn.
  #[cfg(feature = "mcp")]
  pub(crate) fn forget_answer(&mut self, ticket: GameConsoleTicket) {
    self.answered.retain(|answered| answered.ticket != ticket);

    for flight in &mut self.flights {
      if flight.ticket == ticket {
        flight.is_handed = true;
      }
    }
  }

  /// How many agents' answers wait to be taken.
  #[cfg(all(test, feature = "mcp"))]
  pub(crate) fn count_answered(&self) -> usize {
    self.answered.len()
  }
}
