use std::cell::{Ref, RefCell};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xrf_error::XrfResult;
use xrf_game_command::{CommandSignature, CommandValues};
use xrf_game_console::{ConsoleAnswer, Pending};
use xrf_game_endpoint::{GameEndpoint, GameEndpointMessage};
use xrf_game_loop::GameLoop;
use xrf_game_platform::PlatformEvent;
use xrf_game_presentation::{
  GameConsoleRequestId, GameConsoleSource, GameLayer, GameLayerContext, GameQuitReason, GameScreenshotAnswer,
  GameScreenshotKind, GameScreenshotPlace, GameScreenshotRequest, GameSoundRead, GameStreamedLevel,
};
use xrf_game_server::{GameFlowStage, GameSimulation};
use xrf_game_state::GameState;
use xrf_game_wire::{
  GameCaptureMode, GameConsoleResult, GameDescription, GameRequest, GameRequestKind, GameResponse, GameWaitRequest,
};

use crate::control::game_control_input::GameControlInput;
use crate::control::game_control_wait::GameControlWait;
use crate::control::game_wait::GameWait;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::game_wait_log::GameWaitLog;
use crate::control::read::declared::game_control_sound_read::GameControlSoundRead;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::control::read::game_reads::GameReads;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::game_tools_state::GameToolsState;
use crate::read::status::game_status_shown::GameStatusShown;

/// Control endpoint handler, the topmost presentation layer: reads, the game's description, exposed commands, input,
/// console lines, waits, captures and quit.
///
/// Each frame runs in an order the bridge relies on: announce readiness once, answer finished input, answer waits, take
/// messages in order, then answer waits again. A request that fails `GameRequestKind::check` is answered with the
/// refusal. Requests still pending when play ends are answered as failed.
pub struct GameControlLayer {
  /// Source of requests and sink of answers.
  endpoint: GameEndpoint,
  /// Whether a game was started at launch; readiness then waits until it is played with its level drawn whole, instead
  /// of for the first drawn frame.
  is_starting: bool,
  /// Reads the endpoint answers.
  reads: GameReads,
  /// Last sound read of the endpoint, separate from the audio panel's.
  sound: GameSoundRead,
  /// Whether readiness was announced.
  is_announced: bool,
  /// Played input and its pending requests.
  input: GameControlInput,
  /// Requests waiting for a console line, a loop read, a capture or a goal, in arrival order.
  waits: Vec<GameControlWait>,
  /// Log watched by waits.
  log: GameWaitLog,
  /// Tools' state, for panel and status reads.
  tools: Rc<RefCell<GameToolsState>>,
}

impl GameControlLayer {
  /// Failure of a capture whose writer stopped before answering.
  pub(crate) const WRITER_GONE: &'static str = "the screenshot writer stopped before it answered";

  /// Deadline for console lines and loop reads, 5 s past the bridge's own wait.
  const ANSWER_DEADLINE: Duration = GameRequest::ANSWER_WAIT.saturating_add(Duration::from_secs(5));

  /// Failure of requests still pending when play ends.
  const ENDED: &'static str = "the game ended before it answered";

  /// Creates a handler for `endpoint` with waits watching `log` and reads over the tools' state `tools`.
  ///
  /// With `is_starting`, readiness waits for the game started at launch to be played.
  pub(crate) fn new(
    endpoint: GameEndpoint,
    is_starting: bool,
    log: GameWaitLog,
    tools: Rc<RefCell<GameToolsState>>,
  ) -> Self {
    Self {
      endpoint,
      is_starting,
      reads: GameReads::default(),
      sound: GameSoundRead::every(GameControlSoundRead::PERIOD),
      is_announced: false,
      input: GameControlInput::default(),
      waits: Vec::new(),
      log,
      tools,
    }
  }

  /// Runs one frame in the order the type documents.
  fn serve(&mut self, context: &mut GameLayerContext<'_>) {
    // A load can be played before its level is whole, so the flow stage alone does not mean ready.
    let is_ready: bool = if self.is_starting {
      context.server.get_stage() == GameFlowStage::Playing && context.view.is_ready()
    } else {
      context.view.count_drawn() > 0
    };

    if !self.is_announced && is_ready {
      self.is_announced = true;
      self.endpoint.announce_ready(
        context
          .server
          .get_simulation()
          .map(|simulation| simulation.get_level().to_owned()),
      );
    }

    for response in self.input.take_answered() {
      self.endpoint.answer(&response);
    }

    self.answer_waits(context);

    while let Some(message) = self.endpoint.take_message() {
      match message {
        GameEndpointMessage::Request(GameRequest { id, kind }) => {
          if let Some(reason) = kind.check() {
            self.endpoint.answer(&GameResponse::fail(&id, reason));
          } else if self.take(id, kind, context) {
            return;
          }
        }
        GameEndpointMessage::Unreadable(refusal) => self.endpoint.answer(&refusal),
        GameEndpointMessage::Left => self.leave(context),
        GameEndpointMessage::Ended => {
          context.quit(GameQuitReason::BridgeEnded);

          return;
        }
      }
    }

    self.answer_waits(context);
  }

  /// Runs checked request `kind`, answering `id` now or later, and returns whether the request ended play.
  fn take(&mut self, id: String, kind: GameRequestKind, context: &mut GameLayerContext<'_>) -> bool {
    let now: Instant = Instant::now();

    match kind {
      GameRequestKind::Quit => {
        self
          .endpoint
          .answer(&GameResponse::succeed(&id, json!({ "quitting": true })));
        context.quit(GameQuitReason::BridgeAsked);

        return true;
      }
      GameRequestKind::Input { inputs } => {
        if let Err(reason) = self.input.schedule(id.clone(), inputs, now) {
          self.endpoint.answer(&GameResponse::fail(&id, reason));
        }
      }
      GameRequestKind::Console { line } => {
        let request_id: GameConsoleRequestId = context.run_console(&line, GameConsoleSource::Agent);

        self.waits.push(GameControlWait::Console {
          id,
          request_id,
          deadline: now + Self::ANSWER_DEADLINE,
        });
      }
      GameRequestKind::Describe => match serde_json::to_value(self.endpoint.get_described()) {
        Ok(described) => self.endpoint.answer(&GameResponse::succeed(&id, described)),
        Err(error) => self.endpoint.answer(&GameResponse::fail(
          &id,
          format!("the description cannot be written: {error}"),
        )),
      },
      GameRequestKind::Command { name, values } => match self.call(context, &name, &values) {
        Ok(request_id) => self.waits.push(GameControlWait::Console {
          id,
          request_id,
          deadline: now + Self::ANSWER_DEADLINE,
        }),
        Err(reason) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
      },
      GameRequestKind::Wait(request) => self.wait(id, request, context),
      GameRequestKind::Read { name, values } => {
        let tools: Ref<'_, GameToolsState> = self.tools.borrow();
        let mut line: GameReadLine<'_> = GameReadLine {
          context: &GamePanelContext::of(context, &tools, now),
          show: &|| GameStatusShown::read(context, &tools, now),
          sound: &mut self.sound,
        };

        match self.reads.run(&name, &values, &mut line) {
          GameReadReply::Now(Ok(result)) => self.endpoint.answer(&GameResponse::succeed(&id, result)),
          GameReadReply::Now(Err(reason)) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
          GameReadReply::Later(pending) => self.waits.push(GameControlWait::Answer {
            id,
            pending: pending.until(now + Self::ANSWER_DEADLINE, Self::describe_unanswered("the game loop")),
          }),
        }
      }
      GameRequestKind::Capture { mode } => {
        let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

        GameScreenshotRequest {
          kind: Self::get_capture_kind(mode),
          place: GameScreenshotPlace::Captures,
          reply,
        }
        .take(context);
        self.waits.push(GameControlWait::Answer {
          id,
          pending: Self::follow_capture(answer).until(
            now + Self::ANSWER_DEADLINE,
            Self::describe_unanswered("the screenshot writer"),
          ),
        });
      }
    }

    false
  }

  /// Returns the screenshot kind for capture `mode`.
  pub(crate) fn get_capture_kind(mode: GameCaptureMode) -> GameScreenshotKind {
    match mode {
      GameCaptureMode::Tools => GameScreenshotKind::Tools,
      GameCaptureMode::Clean => GameScreenshotKind::Clean,
    }
  }

  /// Runs exposed command `name` with values `given` through the console, returning the id under which its answer
  /// comes.
  ///
  /// # Errors
  ///
  /// Refuses a name the description does not expose, and values the command's signature refuses.
  fn call(
    &self,
    context: &mut GameLayerContext<'_>,
    name: &str,
    given: &Value,
  ) -> Result<GameConsoleRequestId, String> {
    let refused = || format!("'{name}' is no command the bridge offers as a tool");
    let description: &GameDescription = self.endpoint.get_description();
    let is_exposed: bool = description
      .console
      .commands
      .iter()
      .any(|command| command.name == name && command.exposure.is_some());

    if !is_exposed {
      return Err(refused());
    }

    let signature: CommandSignature = context.find_signature(name).ok_or_else(refused)?;
    let values: CommandValues = CommandValues::read_json(&signature, given).map_err(|error| error.to_string())?;

    Ok(context.run_values(&signature, &values, GameConsoleSource::Agent))
  }

  /// Arms the wait `request`, then runs its console line, so the line can meet the goal.
  ///
  /// A goal that cannot be armed, such as a tick goal without a loop, is answered as failed at once.
  fn wait(&mut self, id: String, request: GameWaitRequest, context: &mut GameLayerContext<'_>) {
    let timeout: Duration = request.get_timeout();
    let GameWaitRequest { until, console, .. } = request;
    let game_loop: Option<&GameLoop<GameState>> = context.server.get_simulation().map(GameSimulation::get_loop);

    match GameWaitGoal::of(until, game_loop, &self.log) {
      Ok(goal) => {
        let mut wait: GameWait = GameWait::new(id, goal, timeout, Instant::now());

        wait.console = console.map(|line| context.run_console(&line, GameConsoleSource::Agent));
        self.waits.push(GameControlWait::Wait(wait));
      }
      Err(reason) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
    }
  }

  /// Drops the departed bridge's waits, their console answers and its input, releasing held keys, without answering.
  fn leave(&mut self, context: &mut GameLayerContext<'_>) {
    for wait in self.waits.drain(..) {
      if let Some(request_id) = wait.get_request_id() {
        context.forget_console_answer(request_id);
      }
    }

    self.input.leave(Instant::now());
  }

  /// Answers the waits that ended or passed their deadline, keeping the rest.
  fn answer_waits(&mut self, context: &mut GameLayerContext<'_>) {
    let endpoint: &mut GameEndpoint = &mut self.endpoint;
    let now: Instant = Instant::now();

    self
      .waits
      .retain_mut(|wait| match Self::try_answer(wait, context, now) {
        Some(response) => {
          // The request is answered, so a console answer still to come is not needed.
          if let Some(request_id) = wait.get_request_id() {
            context.forget_console_answer(request_id);
          }

          endpoint.answer(&response);

          false
        }
        None => true,
      });
  }

  /// Returns the answer to `wait` once available at `now`: a console answer, read JSON, a met or failed goal, or a
  /// deadline failure.
  fn try_answer(wait: &mut GameControlWait, context: &mut GameLayerContext<'_>, now: Instant) -> Option<GameResponse> {
    match wait {
      GameControlWait::Console {
        id,
        request_id,
        deadline,
      } => match context.take_console_answer(*request_id) {
        Some(answer) => Some(Self::describe_console_answer(id, answer)),
        None => (now >= *deadline).then(|| GameResponse::fail(id, Self::describe_unanswered("the console line"))),
      },
      GameControlWait::Answer { id, pending } => match pending.try_take(now)?.and_then(|answer| answer) {
        Ok(result) => Some(GameResponse::succeed(id, result)),
        Err(reason) => Some(GameResponse::fail(id, reason)),
      },
      GameControlWait::Wait(wait) => {
        if let Some(request_id) = wait.console
          && let Some(answer) = context.take_console_answer(request_id)
          && let Some(reason) = wait.hear_console(answer)
        {
          return Some(GameResponse::fail(&wait.id, reason));
        }

        let game_loop: Option<&GameLoop<GameState>> = context.server.get_simulation().map(GameSimulation::get_loop);
        let levels: Vec<GameStreamedLevel> = context
          .flow
          .get_running()
          .zip(context.server.get_simulation())
          .map(|(running, simulation)| running.list_levels(context.view, simulation.get_level()))
          .unwrap_or_default();

        Some(match wait.check(context.server.get_stage(), &levels, game_loop, now)? {
          Ok(result) => GameResponse::succeed(&wait.id, result),
          Err(reason) => GameResponse::fail(&wait.id, reason),
        })
      }
    }
  }

  /// Creates the response `id` from console `answer`: its lines and typed value (`GameConsoleResult`), or a failure
  /// when refused.
  pub(crate) fn describe_console_answer(id: &str, answer: ConsoleAnswer) -> GameResponse {
    let ConsoleAnswer {
      lines,
      is_failed,
      value,
    } = answer;

    if is_failed {
      GameResponse::fail(id, lines.join("\n"))
    } else {
      GameResponse::succeed(id, json!(GameConsoleResult { lines, value }))
    }
  }

  /// Formats the failure of a request that `who` did not answer by its deadline.
  fn describe_unanswered(who: &str) -> String {
    format!(
      "{who} gave no answer in {} s, past the bridge's wait for it",
      Self::ANSWER_DEADLINE.as_secs()
    )
  }

  /// Awaits a capture's `answer` as JSON of its path, sizes and metadata; it fails with [`Self::WRITER_GONE`] when the
  /// writer stopped first.
  pub(crate) fn follow_capture(answer: Receiver<GameScreenshotAnswer>) -> Pending<Result<Value, String>> {
    Pending::new(
      answer,
      |answer: GameScreenshotAnswer| {
        serde_json::to_value(answer?).map_err(|error| format!("the capture's answer cannot be written: {error}"))
      },
      Self::WRITER_GONE,
    )
  }
}

impl Drop for GameControlLayer {
  /// Answers every pending request as failed before the endpoint closes, so a waiting bridge receives the reason.
  fn drop(&mut self) {
    for id in self.input.take_unanswered() {
      self.endpoint.answer(&GameResponse::fail(&id, Self::ENDED));
    }

    for wait in self.waits.drain(..) {
      self.endpoint.answer(&GameResponse::fail(wait.get_id(), Self::ENDED));
    }
  }
}

impl GameLayer<GameLayerContext<'_>> for GameControlLayer {
  /// Appends due input to `events`, which every layer receives as window events.
  fn feed(&mut self, at: Duration, events: &mut Vec<PlatformEvent>) {
    self.input.feed(Instant::now(), at, events);
  }

  /// Handles the frame's requests and messages.
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    self.serve(context);

    Ok(())
  }

  /// Returns when the next input falls due, an input request ends or the first wait expires, or `None` when nothing is
  /// pending.
  ///
  /// New requests, published frames and matched log records wake the main thread themselves.
  fn get_due(&self) -> Option<Instant> {
    self
      .input
      .get_due()
      .into_iter()
      .chain(self.waits.iter().filter_map(GameControlWait::get_deadline))
      .min()
  }
}
