use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopFrame, LoopPace, LoopStatus};
use xrf_game_presentation::{GameConsoleRequestId, GameStreamedLevel};
use xrf_game_server::GameFlowStage;
use xrf_game_state::{GameClock, GameFrame, GameState};
use xrf_logging::LogEntry;

use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::read::game_read_line::GameReadLine;

/// Wait taken by the control endpoint, polled each frame and on loop or log wakes. Tick and time goals fail at once
/// when the loop is stopped or stands still short of them; every goal fails at its timeout. A met goal is held until
/// its console line answers, so a met wait always carries that answer.
#[derive(Debug)]
pub(crate) struct GameWait {
  /// Request id.
  pub(crate) id: String,
  /// Goal.
  pub(crate) goal: GameWaitGoal,
  /// Timeout, named in the failure.
  pub(crate) timeout: Duration,
  /// Deadline.
  pub(crate) deadline: Instant,
  /// Console line run once armed, until its answer is heard.
  pub(crate) console: Option<GameConsoleRequestId>,
  /// Console line answer, once heard.
  pub(crate) console_lines: Option<Vec<String>>,
  /// Whether the goal was met, held while the console line is unheard.
  is_met: bool,
  /// Record a log goal met.
  entry: Option<LogEntry>,
}

impl GameWait {
  /// Creates a wait for `goal` taken at `now`, failing after `timeout`, without a console line.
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

  /// Records the console line's answer; returns a failure reason when the line was refused, since it can meet nothing.
  pub(crate) fn hear_console(&mut self, answer: ConsoleAnswer) -> Option<String> {
    self.console = None;

    if answer.is_failed {
      return Some(format!("The console line was refused: {}", answer.lines.join("; ")));
    }

    self.console_lines = Some(answer.lines);

    None
  }

  /// Returns the answer at `now` against the flow at `stage`, the `levels` the view holds and `game_loop` (`None`
  /// without a game). Met: flow, tick, time of day, simulation state, matched record and console answer, once the line
  /// answered. Failed: loop stopped or
  /// faulted, stands still short of a tick or time goal, or timeout; `None` while waiting.
  pub(crate) fn check(
    &mut self,
    stage: GameFlowStage,
    levels: &[GameStreamedLevel],
    game_loop: Option<&GameLoop<GameState>>,
    now: Instant,
  ) -> Option<Result<Value, String>> {
    // The pace is published after the frame it stands at, so a pace read before the latest frame is never newer than
    // it: a still pace read so has no later frame still to come.
    let pace: Option<LoopPace> = game_loop.map(|game_loop| game_loop.get_snapshots().get_pace());
    let latest: Option<Arc<LoopFrame<GameFrame>>> =
      game_loop.and_then(|game_loop| game_loop.get_snapshots().get_latest());

    match &self.goal {
      GameWaitGoal::Log(watch) => {
        if !self.is_met
          && let Some(entry) = watch.take_met()
        {
          self.is_met = true;
          self.entry = Some(entry);
        }
      }
      // Met only once the line run with it answered, as a `start` is taken before its game opens.
      GameWaitGoal::Flow(goal) => self.is_met |= self.console.is_none() && stage == *goal,
      GameWaitGoal::Level { name, state } => {
        self.is_met |= self.console.is_none() && GameWaitGoal::is_level_reached(name, *state, levels);
      }
      goal => {
        let Some(game_loop) = game_loop else {
          return Some(Err(String::from(GameReadLine::NO_LOOP)));
        };

        match game_loop.get_snapshots().get_status() {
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
      return Some(Ok(self.describe_met(stage, latest.as_deref(), pace.as_ref())));
    }

    (now >= self.deadline).then(|| Err(self.describe_timeout(stage, latest.as_deref(), pace.as_ref())))
  }

  /// Describes a goal met at flow `stage` and the latest `frame` with loop `pace`, plus the matched record and console
  /// answer.
  fn describe_met(
    &mut self,
    stage: GameFlowStage,
    frame: Option<&LoopFrame<GameFrame>>,
    pace: Option<&LoopPace>,
  ) -> Value {
    let mut met: Map<String, Value> = Map::new();

    met.insert(String::from("met"), Value::Bool(true));
    met.insert(String::from("flow"), json!(stage.get_name()));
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

  /// Describes a timeout: goal met but console line unheard, or where the flow stood at `stage` and the loop at `frame`
  /// and `pace`, or that none runs.
  fn describe_timeout(
    &self,
    stage: GameFlowStage,
    frame: Option<&LoopFrame<GameFrame>>,
    pace: Option<&LoopPace>,
  ) -> String {
    let waited: f64 = self.timeout.as_secs_f64();
    let flow: &str = stage.get_name();

    match (self.is_met, frame, pace) {
      (true, ..) => format!("Met, but its console line gave no answer in {waited} s"),
      (false, Some(frame), Some(pace)) => {
        format!(
          "Not met in {waited} s: the flow stands at {flow}, the loop at tick {}, {pace}",
          frame.tick
        )
      }
      _ => format!("Not met in {waited} s: the flow stands at {flow}, no game loop runs"),
    }
  }
}
