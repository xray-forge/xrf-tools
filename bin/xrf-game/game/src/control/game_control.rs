use std::collections::VecDeque;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use image::{ImageFormat, RgbaImage};
use serde_json::{Value, json};
use xrf_error::XrfResult;
use xrf_game_console::ConsoleAnswer;
use xrf_game_mcp::{GameEndpoint, GameEvent, GameInput, GameRequest, GameRequestKind, GameResponse};
use xrf_game_movement::{MovementCamera, MovementCommand};
use xrf_game_platform::PlatformEvent;
use xrf_math::glam::Vec3;
use xrf_renderer::RenderCapture;
use xrf_utils::StagedFile;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_ticket::GameConsoleTicket;
use crate::control::game_control_wait::GameControlWait;
use crate::control::game_input_steps::GameInputSteps;
use crate::control::scheduled_input::ScheduledInput;
use crate::control::waiting_answer::WaitingAnswer;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::state::game_command::GameCommand;
use crate::state::game_status::GameStatus;

/// The game's answers to the control endpoint, as the topmost presentation layer: where it stands, the camera stood
/// where asked, input played as the window would deliver it (fed to every layer with the window's own), a console line
/// run as the drawer runs it, the window's frame written to a file, and a quit. Requests are taken once a frame on the
/// main thread; one whose answer the loop reads (a status, a console line asking the game) is answered by its id in a
/// later frame, polled, never waited on. A request still unanswered as play ends is answered as failed.
pub(crate) struct GameControl {
  endpoint: GameEndpoint,
  level: String,
  captures: Option<PathBuf>,
  /// Whether the bridge was told the level stood ready.
  is_announced: bool,
  /// Input played and not yet delivered, in the order it falls due.
  inputs: VecDeque<ScheduledInput>,
  /// Input requests answered once their last input is delivered, in the order they came.
  waiting: VecDeque<WaitingAnswer>,
  /// Requests answered once the loop read what they asked, in the order they came.
  waits: Vec<GameControlWait>,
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
  const OPENING: &'static str = "the game is still opening; no loop runs yet";

  /// Answers `endpoint`'s requests for the game showing `level`, writing captures to `captures`.
  pub(crate) fn new(endpoint: GameEndpoint, level: &str, captures: Option<PathBuf>) -> Self {
    Self {
      endpoint,
      level: level.to_owned(),
      captures,
      is_announced: false,
      inputs: VecDeque::new(),
      waiting: VecDeque::new(),
      waits: Vec::new(),
      delivered: None,
      scheduled_until: None,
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
        GameRequestKind::Status => match context.flow.get_running() {
          Some(running) => self.waits.push(GameControlWait::Status {
            id,
            status: running.get_loop().snapshot(GameStatus::read),
          }),
          None => self.endpoint.answer(&GameResponse::fail(&id, Self::OPENING)),
        },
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
    let level: &str = &self.level;

    self.waits.retain(|wait| match Self::try_answer(wait, context, level) {
      Some(response) => {
        endpoint.answer(&response);

        false
      }
      None => true,
    });
  }

  /// The answer to `wait` once it came, none while it is awaited: a console line's in the console's own words, a
  /// refused one as an error as the drawer shows it; a status as the bridge reads it, about `level`.
  fn try_answer(wait: &GameControlWait, context: &mut GameLayerContext<'_>, level: &str) -> Option<GameResponse> {
    match wait {
      GameControlWait::Console { id, ticket } => {
        let answer: ConsoleAnswer = context.take_console_answer(*ticket)?;

        Some(if answer.is_failed {
          GameResponse::fail(id, answer.lines.join("\n"))
        } else {
          GameResponse::succeed(id, json!({ "lines": answer.lines }))
        })
      }
      GameControlWait::Status { id, status } => match status.try_recv() {
        Ok(status) => Some(GameResponse::succeed(id, Self::describe(level, &status))),
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(GameResponse::fail(id, "the game loop did not answer its status")),
      },
    }
  }

  /// Stands the camera at `position` looking at `target`, answering the pose, or why the loop did not take it as the
  /// bridge shows a failure: the reason alone, which the bridge names as an error itself.
  fn pose(context: &GameLayerContext<'_>, position: [f32; 3], target: [f32; 3]) -> Result<Value, String> {
    let running: &GameRunning = context.flow.get_running().ok_or(Self::OPENING)?;
    let camera: MovementCamera = MovementCamera::looking_at(Vec3::from(position), Vec3::from(target));

    running
      .send(GameCommand::Movement(MovementCommand::SetCamera(camera)))
      .map_err(|refusal| format!("Not taken: {refusal}"))?;
    // Taken, the look faces the pose's way, as the simulation does with the camera.
    context.flow.get_look().face(camera.get_heading());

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

  /// Where the game showing `level` stands, as `status` read it between two of the loop's ticks.
  fn describe(level: &str, status: &GameStatus) -> Value {
    let camera: MovementCamera = status.camera;

    json!({
      "level": level,
      "tick": status.tick,
      "timeOfDay": status.format_time_of_day(),
      "objects": status.alife.objects,
      "online": status.alife.online,
      "squads": status.alife.squads,
      "members": status.alife.members,
      "camera": {
        "position": camera.position.to_array(),
        "forward": camera.get_forward().to_array(),
      },
    })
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

  /// When the next played input falls due, none while none waits; a request arriving wakes the main thread itself.
  fn get_due(&self) -> Option<Instant> {
    self.inputs.front().map(|input| input.due)
  }
}
