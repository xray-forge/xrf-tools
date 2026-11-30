use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xrf_error::XrfResult;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::GameLoop;
use xrf_game_mcp::{
  GameCaptureMode, GameEndpoint, GameEndpointMessage, GameEvent, GameRequest, GameRequestKind, GameResponse,
  GameWaitRequest,
};
use xrf_game_platform::PlatformEvent;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_control_input::GameControlInput;
use crate::control::game_control_pose::GameControlPose;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_control_wait::GameControlWait;
use crate::control::game_read_reply::GameReadReply;
use crate::control::game_wait::GameWait;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::game_wait_log::GameWaitLog;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::read::game_status_shown::GameStatusShown;
use crate::run::game_running::GameRunning;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_state::GameState;

/// The game's answers to the control endpoint, as the topmost presentation layer: what a developer panel shows, read
/// as JSON, the actor's or a free camera stood where asked, input played as the window would deliver it (fed to every
/// layer with the window's own), a console line run as the drawer runs it, a wait for a tick, game time or a log
/// record, a capture handed to the screenshot writer and answered once its file is written, never waited on here, and a
/// quit. A request still unanswered as play ends is answered as failed.
///
/// Each frame settles in one order, a rule the bridge's answers rely on:
/// 1. the level ready is announced, once;
/// 2. input requests whose input has run out are answered (`GameControlInput`);
/// 3. requests waiting on the loop, the console, the screenshot writer or a goal are answered where their answer came
///    or their deadline passed;
/// 4. every message waiting is taken in the order it came: a request is checked (`GameRequestKind::check`), then done
///    or kept until its answer comes; a bridge leaving drops all it asked and lets go of what its input holds; the
///    starting bridge's input ending, or a quit, ends play and leaves the messages after it;
/// 5. waiting requests are answered again, so one answered at once is answered in the frame it came.
pub(crate) struct GameControl {
  /// The endpoint requests come from and answers go to.
  endpoint: GameEndpoint,
  /// The level shown, as the ready event names it.
  level: String,
  /// What reads what the panels show, with its own sound read.
  read: GameControlRead,
  /// Whether the bridge was told the level stood ready.
  is_announced: bool,
  /// The input played and the requests answered once it ran out.
  input: GameControlInput,
  /// Requests answered once the loop read what they asked, or their goal is met, in the order they came.
  waits: Vec<GameControlWait>,
  /// The log as waits watch it.
  log: GameWaitLog,
}

impl GameControl {
  /// What a capture whose writer stopped before it answered is answered with.
  const WRITER_GONE: &'static str = "the screenshot writer stopped before it answered";

  /// How long a console line or a read of the loop is held for its answer: past the bridge's wait for it, by when
  /// nobody waits for it any more.
  const ANSWER_DEADLINE: Duration = GameRequest::ANSWER_WAIT.saturating_add(Duration::from_secs(5));

  /// What a request still unanswered as play ends is answered with.
  const ENDED: &'static str = "the game ended before it answered";

  /// Answers `endpoint`'s requests for the game showing `level`, its waits watching `log`.
  pub(crate) fn new(endpoint: GameEndpoint, level: &str, log: GameWaitLog) -> Self {
    Self {
      endpoint,
      level: level.to_owned(),
      read: GameControlRead::default(),
      is_announced: false,
      input: GameControlInput::default(),
      waits: Vec::new(),
      log,
    }
  }

  /// Settles one frame in the order the type's rule states.
  fn serve(&mut self, context: &mut GameLayerContext<'_>) {
    if !self.is_announced && context.view.is_ready() {
      self.is_announced = true;
      self.endpoint.announce(&GameEvent::Ready {
        level: self.level.clone(),
      });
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
        GameEndpointMessage::Left => self.leave(context),
        GameEndpointMessage::Ended => {
          context.quit();

          return;
        }
      }
    }

    self.answer_waits(context);
  }

  /// Does the request `kind`, checked in bounds, answering it by `id` now or keeping it until its answer comes;
  /// answers whether it ended play.
  fn take(&mut self, id: String, kind: GameRequestKind, context: &mut GameLayerContext<'_>) -> bool {
    let now: Instant = Instant::now();

    match kind {
      GameRequestKind::Quit => {
        self
          .endpoint
          .answer(&GameResponse::succeed(&id, json!({ "quitting": true })));
        context.quit();

        return true;
      }
      GameRequestKind::Input { inputs } => {
        if let Err(reason) = self.input.schedule(id.clone(), inputs, now) {
          self.endpoint.answer(&GameResponse::fail(&id, reason));
        }
      }
      GameRequestKind::Console { line } => {
        let ticket: GameConsoleTicket = context.run_console(&line, GameConsoleAsker::Agent);

        self.waits.push(GameControlWait::Console {
          id,
          ticket,
          deadline: now + Self::ANSWER_DEADLINE,
        });
      }
      GameRequestKind::Wait(request) => self.wait(id, request, context),
      GameRequestKind::Read { subject } => {
        let lent: GamePanelLent<'_> = GamePanelLent::of(context, now);
        let shown: GameStatusShown = GameStatusShown::read(context, now);

        match self.read.read(subject, &lent, &shown, &self.level) {
          GameReadReply::Now(Ok(result)) => self.endpoint.answer(&GameResponse::succeed(&id, result)),
          GameReadReply::Now(Err(reason)) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
          GameReadReply::Later(pending) => self.waits.push(GameControlWait::Read {
            id,
            pending,
            deadline: now + Self::ANSWER_DEADLINE,
          }),
        }
      }
      GameRequestKind::Pose {
        position,
        target,
        camera,
      } => {
        let pose: GameControlPose = GameControlPose {
          position,
          target,
          camera,
        };

        self.endpoint.answer(&match Self::pose(context, &pose) {
          Ok(result) => GameResponse::succeed(&id, result),
          Err(reason) => GameResponse::fail(&id, reason),
        });
      }
      GameRequestKind::Capture { mode } => {
        let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

        context.take_screenshot(GameScreenshotAsk {
          kind: Self::get_capture_kind(mode),
          place: GameScreenshotPlace::Captures,
          reply,
        });
        self.waits.push(GameControlWait::Capture {
          id,
          answer,
          deadline: now + Self::ANSWER_DEADLINE,
        });
      }
    }

    false
  }

  /// The screenshot a capture's `mode` takes.
  pub(crate) fn get_capture_kind(mode: GameCaptureMode) -> GameScreenshotKind {
    match mode {
      GameCaptureMode::Tools => GameScreenshotKind::Tools,
      GameCaptureMode::Clean => GameScreenshotKind::Clean,
    }
  }

  /// Takes the wait `request` asks, its goal armed before its console line runs, so what the line logs or steps can
  /// meet it; or answers at once why not, a tick or time goal while no loop runs yet.
  fn wait(&mut self, id: String, request: GameWaitRequest, context: &mut GameLayerContext<'_>) {
    let timeout: Duration = request.get_timeout();
    let GameWaitRequest { until, console, .. } = request;
    let game_loop: Option<&GameLoop<GameState>> = context.flow.get_running().map(GameRunning::get_loop);

    match GameWaitGoal::of(until, game_loop, &self.log) {
      Ok(goal) => {
        let mut wait: GameWait = GameWait::new(id, goal, timeout, Instant::now());

        wait.console = console.map(|line| context.run_console(&line, GameConsoleAsker::Agent));
        self.waits.push(GameControlWait::Wait(wait));
      }
      Err(reason) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
    }
  }

  /// Forgets everything the bridge that left asked, answering none of it, as nobody hears the answers: its waiting
  /// requests (their console lines' answers forgotten too) and its played input, letting go of what that holds down.
  fn leave(&mut self, context: &mut GameLayerContext<'_>) {
    for wait in self.waits.drain(..) {
      if let Some(ticket) = wait.get_ticket() {
        context.forget_console_answer(ticket);
      }
    }

    self.input.leave(Instant::now());
    log::info!("The bridge left: its unanswered requests are dropped and its held input let go");
  }

  /// Answers each waiting request whose answer came or whose deadline passed, by its id, keeping the rest.
  fn answer_waits(&mut self, context: &mut GameLayerContext<'_>) {
    let endpoint: &GameEndpoint = &self.endpoint;
    let now: Instant = Instant::now();

    self
      .waits
      .retain_mut(|wait| match Self::try_answer(wait, context, now) {
        Some(response) => {
          // A console line's answer still to come is nobody's once its request is answered.
          if let Some(ticket) = wait.get_ticket() {
            context.forget_console_answer(ticket);
          }

          endpoint.answer(&response);

          false
        }
        None => true,
      });
  }

  /// The answer to `wait` at `now` once it came, none while it is awaited: a console line's in the console's own words,
  /// a refused one as an error as the drawer shows it; a read's JSON, or why the loop did not answer it; a wait's goal
  /// met, or why it was not; and, past its deadline, why it was not answered.
  fn try_answer(wait: &mut GameControlWait, context: &mut GameLayerContext<'_>, now: Instant) -> Option<GameResponse> {
    match wait {
      GameControlWait::Console { id, ticket, deadline } => match context.take_console_answer(*ticket) {
        Some(ConsoleAnswer {
          is_failed: true, lines, ..
        }) => Some(GameResponse::fail(id, lines.join("\n"))),
        Some(answer) => Some(GameResponse::succeed(id, json!({ "lines": answer.lines }))),
        None => (now >= *deadline).then(|| GameResponse::fail(id, Self::describe_unanswered("the console line"))),
      },
      GameControlWait::Read { id, pending, deadline } => match pending.try_take() {
        Some(Ok(result)) => Some(GameResponse::succeed(id, result)),
        Some(Err(reason)) => Some(GameResponse::fail(id, reason)),
        None => (now >= *deadline).then(|| GameResponse::fail(id, Self::describe_unanswered("the game loop"))),
      },
      GameControlWait::Capture { id, answer, deadline } => Self::try_capture(id, answer).or_else(|| {
        (now >= *deadline).then(|| GameResponse::fail(id, Self::describe_unanswered("the screenshot writer")))
      }),
      GameControlWait::Wait(wait) => {
        if let Some(ticket) = wait.console
          && let Some(answer) = context.take_console_answer(ticket)
          && let Some(reason) = wait.hear_console(answer)
        {
          return Some(GameResponse::fail(&wait.id, reason));
        }

        let game_loop: Option<&GameLoop<GameState>> = context.flow.get_running().map(GameRunning::get_loop);

        Some(match wait.check(game_loop, now)? {
          Ok(result) => GameResponse::succeed(&wait.id, result),
          Err(reason) => GameResponse::fail(&wait.id, reason),
        })
      }
    }
  }

  /// Why a request `who` was to answer was given up at its deadline.
  fn describe_unanswered(who: &str) -> String {
    format!(
      "{who} gave no answer in {} s, past the bridge's wait for it",
      Self::ANSWER_DEADLINE.as_secs()
    )
  }

  /// Stands `pose`'s camera in the running game, as `GameControlPose::stand` answers it.
  fn pose(context: &GameLayerContext<'_>, pose: &GameControlPose) -> Result<Value, String> {
    pose.stand(
      context.flow.get_running().map(GameRunning::get_loop),
      context.flow.get_viewpoint(),
      Instant::now(),
    )
  }

  /// The answer to the capture `id` once the writer answered on `answer`, none while it writes: the file written, as
  /// its path, sizes and metadata, or why none was, the reason alone, which the bridge says the game refused.
  pub(crate) fn try_capture(id: &str, answer: &Receiver<GameScreenshotAnswer>) -> Option<GameResponse> {
    match answer.try_recv() {
      Ok(Ok(saved)) => Some(match serde_json::to_value(&saved) {
        Ok(result) => GameResponse::succeed(id, result),
        Err(error) => GameResponse::fail(id, format!("the capture's answer cannot be written: {error}")),
      }),
      Ok(Err(reason)) => Some(GameResponse::fail(id, reason)),
      Err(TryRecvError::Empty) => None,
      Err(TryRecvError::Disconnected) => Some(GameResponse::fail(id, Self::WRITER_GONE)),
    }
  }
}

impl Drop for GameControl {
  /// Answers every request still unanswered as failed, input and reads alike, before the endpoint closes, so a bridge
  /// waiting on one hears why rather than waiting out its own time.
  fn drop(&mut self) {
    for id in self.input.take_unanswered() {
      self.endpoint.answer(&GameResponse::fail(&id, Self::ENDED));
    }

    for wait in self.waits.drain(..) {
      self.endpoint.answer(&GameResponse::fail(wait.get_id(), Self::ENDED));
    }
  }
}

impl GameLayer<GameLayerContext<'_>> for GameControl {
  /// Appends the played input that fell due, for every layer to be offered as the window's own.
  fn feed(&mut self, at: Duration, events: &mut Vec<PlatformEvent>) {
    self.input.feed(Instant::now(), at, events);
  }

  /// Settles the frame's requests and messages (`serve`).
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    self.serve(context);

    Ok(())
  }

  /// When the next played input falls due, an input request's last step runs out, or the first waiting request's
  /// deadline passes, none while none waits; a request arriving, a frame published and a watched record met wake the
  /// main thread themselves.
  fn get_due(&self) -> Option<Instant> {
    self
      .input
      .get_due()
      .into_iter()
      .chain(self.waits.iter().map(GameControlWait::get_deadline))
      .min()
  }
}
