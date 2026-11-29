use std::collections::VecDeque;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use image::{ImageFormat, RgbaImage};
use serde_json::{Value, json};
use xrf_error::XrfResult;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::GameLoop;
use xrf_game_mcp::{GameEndpoint, GameEvent, GameInput, GameRequest, GameRequestKind, GameResponse, GameWaitRequest};
use xrf_game_movement::{MovementCamera, MovementCommand};
use xrf_game_platform::PlatformEvent;
use xrf_math::glam::Vec3;
use xrf_renderer::RenderCapture;
use xrf_utils::StagedFile;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::console::lent::game_console_pace::GameConsolePace;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_control_wait::GameControlWait;
use crate::control::game_input_steps::GameInputSteps;
use crate::control::game_read_reply::GameReadReply;
use crate::control::game_wait::GameWait;
use crate::control::game_wait_goal::GameWaitGoal;
use crate::control::game_wait_log::GameWaitLog;
use crate::control::scheduled_input::ScheduledInput;
use crate::control::waiting_answer::WaitingAnswer;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;

/// The game's answers to the control endpoint, as the topmost presentation layer: what a developer panel shows, read as
/// JSON, the camera stood where asked, input played as the window would deliver it (fed to every layer with the
/// window's own), a console line run as the drawer runs it, a wait for a tick, game time or a log record, the window's
/// frame written to a file, and a quit. Requests are taken once a frame on the main thread; one whose answer the loop
/// reads (a read of the loop, a console line asking the game) or a goal meets (a wait) is answered by its id in a later
/// frame, polled, never waited on. A request still unanswered as play ends is answered as failed.
pub(crate) struct GameControl {
  endpoint: GameEndpoint,
  level: String,
  captures: Option<PathBuf>,
  /// What reads what the panels show, with its own sound read.
  read: GameControlRead,
  /// Whether the bridge was told the level stood ready.
  is_announced: bool,
  /// Input played and not yet delivered, in the order it falls due.
  inputs: VecDeque<ScheduledInput>,
  /// Input requests answered once their last input is delivered, in the order they came.
  waiting: VecDeque<WaitingAnswer>,
  /// Requests answered once the loop read what they asked, or their goal is met, in the order they came.
  waits: Vec<GameControlWait>,
  /// The log as waits watch it.
  log: GameWaitLog,
  /// When input was last delivered up to.
  delivered: Option<Instant>,
  /// When the input played so far runs out, its last wait included; the next request's input starts there.
  scheduled_until: Option<Instant>,
}

impl GameControl {
  /// How long a capture waits for the next frame: a minimised window draws none.
  const CAPTURE_WAIT: Duration = Duration::from_secs(10);

  /// What a request still unanswered as play ends is answered with.
  const ENDED: &'static str = "the game ended before it answered";

  /// What a request needing the running game is answered with while it opens.
  const OPENING: &'static str = GameControlRead::OPENING;

  /// Answers `endpoint`'s requests for the game showing `level`, writing captures to `captures`, its waits watching
  /// `log`.
  pub(crate) fn new(endpoint: GameEndpoint, level: &str, captures: Option<PathBuf>, log: GameWaitLog) -> Self {
    Self {
      endpoint,
      level: level.to_owned(),
      captures,
      read: GameControlRead::default(),
      is_announced: false,
      inputs: VecDeque::new(),
      waiting: VecDeque::new(),
      waits: Vec::new(),
      log,
      delivered: None,
      scheduled_until: None,
    }
  }

  /// Takes the wait `request` asks, its goal armed before its console line runs, so what the line logs or steps can
  /// meet it; or answers at once why it is refused, out of bounds or a tick or time goal while no loop runs yet.
  fn wait(&mut self, id: String, request: GameWaitRequest, context: &mut GameLayerContext<'_>) {
    if let Some(reason) = request.check() {
      return self.endpoint.answer(&GameResponse::fail(&id, reason));
    }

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

  /// Tells the bridge the level is ready once it first stands ready, answers input requests whose input is all
  /// delivered and requests whose read came, then takes every request waiting; a quit ends play and leaves the
  /// requests after it. A request answered at once, a console line that reads nothing among them, is answered in this
  /// frame.
  fn serve(&mut self, context: &mut GameLayerContext<'_>) {
    if !self.is_announced && context.view.is_ready() {
      self.is_announced = true;
      self.endpoint.announce(&GameEvent::Ready {
        level: self.level.clone(),
      });
    }

    self.answer_delivered();
    self.answer_waits(context);

    while let Some(GameRequest { id, kind }) = self.endpoint.take_request() {
      match kind {
        GameRequestKind::Quit => {
          self
            .endpoint
            .answer(&GameResponse::succeed(&id, json!({ "quitting": true })));
          context.quit();

          return;
        }
        GameRequestKind::Input { inputs } => {
          if let Err(reason) = self.schedule(id.clone(), inputs) {
            self.endpoint.answer(&GameResponse::fail(&id, reason));
          }
        }
        GameRequestKind::Console { line } => {
          let ticket: GameConsoleTicket = context.run_console(&line, GameConsoleAsker::Agent);

          self.waits.push(GameControlWait::Console { id, ticket });
        }
        GameRequestKind::Wait(request) => self.wait(id, request, context),
        GameRequestKind::Read { subject } => {
          let lent: GamePanelLent<'_> = GamePanelLent::of(context, Instant::now());

          match self.read.read(subject, &lent, &self.level) {
            GameReadReply::Now(Ok(result)) => self.endpoint.answer(&GameResponse::succeed(&id, result)),
            GameReadReply::Now(Err(reason)) => self.endpoint.answer(&GameResponse::fail(&id, reason)),
            GameReadReply::Later(pending) => self.waits.push(GameControlWait::Read { id, pending }),
          }
        }
        GameRequestKind::Pose { position, target } => {
          self.endpoint.answer(&match Self::pose(context, position, target) {
            Ok(result) => GameResponse::succeed(&id, result),
            Err(reason) => GameResponse::fail(&id, reason),
          });
        }
        GameRequestKind::Capture => {
          self
            .endpoint
            .answer(&match Self::capture(self.captures.as_deref(), context.view.capture()) {
              Ok(result) => GameResponse::succeed(&id, result),
              Err(reason) => GameResponse::fail(&id, reason),
            });
        }
      }
    }

    self.answer_waits(context);
  }

  /// Answers each waiting request whose answer came, by its id, keeping the rest.
  fn answer_waits(&mut self, context: &mut GameLayerContext<'_>) {
    let endpoint: &GameEndpoint = &self.endpoint;

    self.waits.retain_mut(|wait| match Self::try_answer(wait, context) {
      Some(response) => {
        endpoint.answer(&response);

        false
      }
      None => true,
    });
  }

  /// The answer to `wait` once it came, none while it is awaited: a console line's in the console's own words, a
  /// refused one as an error as the drawer shows it; a read's JSON, or why the loop did not answer it; a wait's goal
  /// met, or why it was not.
  fn try_answer(wait: &mut GameControlWait, context: &mut GameLayerContext<'_>) -> Option<GameResponse> {
    match wait {
      GameControlWait::Console { id, ticket } => {
        let answer: ConsoleAnswer = context.take_console_answer(*ticket)?;

        Some(if answer.is_failed {
          GameResponse::fail(id, answer.lines.join("\n"))
        } else {
          GameResponse::succeed(id, json!({ "lines": answer.lines }))
        })
      }
      GameControlWait::Read { id, pending } => Some(match pending.try_take()? {
        Ok(result) => GameResponse::succeed(id, result),
        Err(reason) => GameResponse::fail(id, reason),
      }),
      GameControlWait::Wait(wait) => {
        if let Some(ticket) = wait.console
          && let Some(answer) = context.take_console_answer(ticket)
          && let Some(reason) = wait.hear_console(answer)
        {
          return Some(GameResponse::fail(&wait.id, reason));
        }

        let game_loop: Option<&GameLoop<GameState>> = context.flow.get_running().map(GameRunning::get_loop);

        Some(match wait.check(game_loop, Instant::now())? {
          Ok(result) => GameResponse::succeed(&wait.id, result),
          Err(reason) => GameResponse::fail(&wait.id, reason),
        })
      }
    }
  }

  /// Stands the camera at `position` looking at `target`, answering the pose, and that the tick taking it waits for the
  /// game to step again where it is paused; or why the loop did not take it as the bridge shows a failure: the reason
  /// alone, which the bridge names as an error itself.
  fn pose(context: &GameLayerContext<'_>, position: [f32; 3], target: [f32; 3]) -> Result<Value, String> {
    let running: &GameRunning = context.flow.get_running().ok_or(Self::OPENING)?;
    let camera: MovementCamera = MovementCamera::looking_at(Vec3::from(position), Vec3::from(target));

    running
      .send(GameCommand::Movement(MovementCommand::SetCamera(camera)))
      .map_err(|refusal| format!("Not taken: {refusal}"))?;
    // Taken, the look faces the pose's way, as the simulation does with the camera.
    context.flow.get_look().face(camera.get_heading());

    if running.get_pace().is_paused() {
      return Ok(json!({ "position": position, "target": target, "taken": GameConsolePace::TAKEN_LATER }));
    }

    Ok(json!({ "position": position, "target": target }))
  }

  /// Plays `inputs` once those played before have run out, their waits included, the request `id` answered once its
  /// own have; or answers why a step cannot be played, the reason alone, which the bridge names as an error itself.
  fn schedule(&mut self, id: String, inputs: Vec<GameInput>) -> Result<(), String> {
    let now: Instant = Instant::now();
    let mut due: Instant = self.scheduled_until.map_or(now, |until| until.max(now));
    let scheduled: Vec<ScheduledInput> = GameInputSteps::read(inputs, &mut due)?;

    self.scheduled_until = Some(due);
    self.waiting.push_back(WaitingAnswer {
      id,
      due,
      events: scheduled.len(),
    });
    self.inputs.extend(scheduled);

    Ok(())
  }

  /// Answers the input requests whose last input was delivered.
  fn answer_delivered(&mut self) {
    let Some(delivered) = self.delivered else {
      return;
    };

    while let Some(answer) = self.waiting.pop_front_if(|answer| answer.due <= delivered) {
      self.endpoint.answer(&GameResponse::succeed(
        &answer.id,
        json!({ "delivered": answer.events }),
      ));
    }
  }

  /// Waits for the frame `answer` brings and writes it to a PNG file in `captures`, the captures folder, answering its
  /// path, or why it could not as the bridge shows a failure: the reason alone, which the bridge names as an error
  /// itself.
  pub(crate) fn capture(captures: Option<&Path>, answer: Receiver<XrfResult<RenderCapture>>) -> Result<Value, String> {
    let folder: &Path = captures.ok_or("the game has no folder to write captures to")?;
    let capture: RenderCapture = answer
      .recv_timeout(Self::CAPTURE_WAIT)
      .map_err(|_| String::from("the window drew no frame to capture"))?
      .map_err(|error| format!("the renderer read no frame back: {error}"))?;
    let stamp: u128 = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_millis();
    let path: PathBuf = folder.join(format!("capture-{stamp}-{}.png", capture.frame));
    let width: u32 = capture.width;
    let height: u32 = capture.height;
    let image: RgbaImage =
      RgbaImage::from_raw(width, height, capture.pixels).ok_or("the capture's pixels do not fill its size")?;
    let mut png: Vec<u8> = Vec::new();

    image
      .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
      .map_err(|error| format!("the capture cannot be encoded: {error}"))?;
    StagedFile::write_creating_directories(&path, &png)
      .map_err(|error| format!("the capture cannot be written to '{}': {error}", path.display()))?;

    Ok(json!({ "path": path.display().to_string(), "width": width, "height": height }))
  }
}

impl Drop for GameControl {
  /// Answers every request still unanswered as failed, input and reads alike, before the endpoint closes, so a bridge
  /// waiting on one hears why rather than waiting out its own time.
  fn drop(&mut self) {
    for answer in self.waiting.drain(..) {
      self.endpoint.answer(&GameResponse::fail(&answer.id, Self::ENDED));
    }

    for wait in self.waits.drain(..) {
      self.endpoint.answer(&GameResponse::fail(wait.get_id(), Self::ENDED));
    }
  }
}

impl GameLayer<GameLayerContext<'_>> for GameControl {
  /// Appends the played input that fell due, for every layer to be offered as the window's own.
  fn feed(&mut self, at: Duration, events: &mut Vec<PlatformEvent>) {
    let now: Instant = Instant::now();

    while let Some(input) = self.inputs.pop_front_if(|input| input.due <= now) {
      events.push(PlatformEvent { at, kind: input.kind });
    }

    self.delivered = Some(now);
  }

  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    self.serve(context);

    Ok(())
  }

  /// When the next played input falls due or the first wait times out, none while neither waits; a request arriving,
  /// a frame published and a watched record met wake the main thread themselves.
  fn get_due(&self) -> Option<Instant> {
    let deadline: Option<Instant> = self
      .waits
      .iter()
      .filter_map(|wait| match wait {
        GameControlWait::Wait(wait) => Some(wait.deadline),
        GameControlWait::Console { .. } | GameControlWait::Read { .. } => None,
      })
      .min();

    match (self.inputs.front().map(|input| input.due), deadline) {
      (Some(due), Some(deadline)) => Some(due.min(deadline)),
      (due, deadline) => due.or(deadline),
    }
  }
}
