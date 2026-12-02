use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopFrame, LoopPace, LoopStatus};
use xrf_logging::LogEntry;

use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;

/// A wait the control endpoint took, answered once its goal is met or cannot be: polled each frame and whenever the
/// loop or the log's watch wakes the main thread, never waited on. A tick or time goal fails at once where the loop
/// stands still short of it or stopped; every goal fails at its own timeout, naming where the loop stood. A goal met
/// before the console line run with it answered is held until that answer is heard, so a met wait always carries it.
#[derive(Debug)]
pub(crate) struct GameWait {
  /// The request's id, which its answer carries.
  pub id: String,
  /// What it waits for.
  pub goal: GameWaitGoal,
  /// How long it was given, as its failure names it.
  pub timeout: Duration,
  /// When it fails unmet.
  pub deadline: Instant,
  /// The console line run once it was armed, until its answer is heard.
  pub console: Option<GameConsoleTicket>,
  /// The answer's lines of the console line run with it, once heard.
  pub console_lines: Option<Vec<String>>,
  /// Whether its goal was met, held while its console line is unheard.
  is_met: bool,
  /// The record a log goal met, kept until the wait is answered.
  entry: Option<LogEntry>,
}

impl GameWait {
  /// A wait for `goal` taken at `now`, failing unmet `timeout` later, with no console line.
  pub(crate) fn new(id: String, goal: GameWaitGoal, timeout: Duration, now: Instant) -> Self {
    Self {
      id,
      goal,
      timeout,
      deadline: now + timeout,
      console: None,
      console_lines: None,
      is_met: false,
      entry: None,
    }
  }

  /// Hears the answer of the console line run with it: kept for its own answer, or the reason it fails at once where
  /// the line was refused, as a refused line can meet nothing.
  pub(crate) fn hear_console(&mut self, answer: ConsoleAnswer) -> Option<String> {
    self.console = None;

    if answer.is_failed {
      return Some(format!("The console line was refused: {}", answer.lines.join("; ")));
    }

    self.console_lines = Some(answer.lines);

    None
  }

  /// Its answer at `now` against `game_loop`, the running game's, none while no game runs: met (the tick, time of day
  /// and simulation state the loop stood at, the record met and the console line's answer), once the console line run
  /// with it answered; failed (the loop stopped or faulted, or stands still short of a tick or time goal once the
  /// console line answered, or the timeout passed); or none while it waits.
  pub(crate) fn check(
    &mut self,
    game_loop: Option<&GameLoop<GameState>>,
    now: Instant,
  ) -> Option<Result<Value, String>> {
    // The pace is published after the frame it stands at, so a pace read before the latest frame is never newer than
    // it: a still pace read so has no later frame still to come.
    let pace: Option<LoopPace> = game_loop.map(|game_loop| game_loop.get_feed().get_pace());
    let latest: Option<Arc<LoopFrame<GameFrame>>> = game_loop.and_then(|game_loop| game_loop.get_feed().get_latest());

    match &self.goal {
      GameWaitGoal::Log(watch) => {
        if !self.is_met
          && let Some(entry) = watch.take_met()
        {
          self.is_met = true;
          self.entry = Some(entry);
        }
      }
      goal => {
        let Some(game_loop) = game_loop else {
          return Some(Err(String::from(GameControlRead::OPENING)));
        };

        match game_loop.get_feed().get_status() {
          LoopStatus::Running => {}
          LoopStatus::Faulted { tick, message } => {
            return Some(Err(format!("Not met: the game loop faulted at tick {tick}: {message}")));
          }
          LoopStatus::Stopped => return Some(Err(String::from("Not met: the game loop stopped"))),
        }

        self.is_met |= latest.as_deref().is_some_and(|frame| goal.is_reached(frame));

        // Unless the console line run with it is unanswered, as a step it runs is published only by the time it
        // answers.
        if !self.is_met
          && self.console.is_none()
          && let Some(LoopPace::Paused { tick, .. }) = &pace
        {
          return Some(Err(format!(
            "Not met: the loop is paused at tick {tick}, short of {}",
            goal.describe()
          )));
        }
      }
    }

    if self.is_met && self.console.is_none() {
      return Some(Ok(self.describe_met(latest.as_deref(), pace.as_ref())));
    }

    (now >= self.deadline).then(|| Err(self.describe_timeout(latest.as_deref(), pace.as_ref())))
  }

  /// The answer of a goal met at `frame`, the latest, with the loop at `pace`, the log's record where it met one, and
  /// the console line's answer where one was run.
  fn describe_met(&mut self, frame: Option<&LoopFrame<GameFrame>>, pace: Option<&LoopPace>) -> Value {
    let mut met: Map<String, Value> = Map::new();

    met.insert(String::from("met"), Value::Bool(true));
    met.insert(String::from("tick"), json!(frame.map(|frame| frame.tick)));
    met.insert(
      String::from("timeOfDay"),
      json!(frame.map(|frame| GameClock::format_time_of_day(frame.state.time_of_day))),
    );
    met.insert(String::from("simState"), json!(pace.map(ToString::to_string)));
    met.insert(
      String::from("line"),
      json!(self.entry.take().map(|LogEntry { level, target, message }| {
        json!({ "level": level.as_str(), "target": target, "message": message })
      })),
    );
    met.insert(String::from("console"), json!(self.console_lines));

    Value::Object(met)
  }

  /// Why it failed at its timeout: its goal met but its console line unheard, or where the loop stood, at `frame` and
  /// `pace`, or that none runs yet.
  fn describe_timeout(&self, frame: Option<&LoopFrame<GameFrame>>, pace: Option<&LoopPace>) -> String {
    let waited: f64 = self.timeout.as_secs_f64();

    match (self.is_met, frame, pace) {
      (true, ..) => format!("Met, but its console line gave no answer in {waited} s"),
      (false, Some(frame), Some(pace)) => {
        format!("Not met in {waited} s: the loop stands at tick {}, {pace}", frame.tick)
      }
      _ => format!("Not met in {waited} s: no game loop runs yet"),
    }
  }
}
