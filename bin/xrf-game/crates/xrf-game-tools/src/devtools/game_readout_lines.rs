use xrf_game_contract::MovementHeading;
use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_movement::MovementCamera;
use xrf_game_presentation::GameFreeFlight;
use xrf_game_state::{GameClock, GameFrame};
use xrf_math::glam::Vec3;

use crate::draw::game_debug_view::GameDebugView;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;

/// Formatter of the game lines in the developer readouts, from `GamePresentationStatus`.
pub(crate) struct GameReadoutLines;

impl GameReadoutLines {
  /// Frame readout text before the first loop frame.
  const STARTING: &'static str = "Starting";

  /// Day line text when the game has no weather cycle.
  const NO_WEATHER: &'static str = "no weather";

  /// Creates the game lines of the frame readout: `Tick 4210 · paused`, `09:00 · w_clear1`, and `Debug view: Albedo`
  /// while one shows.
  ///
  /// Before the first frame the only line is `Starting`.
  pub(crate) fn create_frame_lines(status: &GamePresentationStatus) -> Vec<String> {
    let cycle: Option<&str> = status.game.as_ref().and_then(|game| game.weather_cycle.as_deref());
    let latest: Option<&LoopFrame<GameFrame>> = status.get_latest();
    let mut lines: Vec<String> = match latest {
      Some(frame) => vec![
        Self::create_tick_line(frame.tick, status.get_sim_state()),
        format!(
          "{} · {}",
          GameClock::format_time_of_day(frame.state.time_of_day),
          cycle.unwrap_or(Self::NO_WEATHER)
        ),
      ],
      None => vec![String::from(Self::STARTING)],
    };

    if status.view.debug_view != GameDebugView::Final {
      lines.push(format!("Debug view: {}", status.view.debug_view.get_title()));
    }

    lines
  }

  /// Formats the tick line: `Tick 4210`, `Tick 4210 · paused` or `Tick 4203 · stepping to 4210`.
  pub(crate) fn create_tick_line(tick: u64, pace: Option<&LoopPace>) -> String {
    match pace {
      Some(LoopPace::Paused { .. }) => format!("Tick {tick} · paused"),
      Some(LoopPace::Stepping { until, .. }) => format!("Tick {tick} · stepping to {until}"),
      Some(LoopPace::Running) | None => format!("Tick {tick}"),
    }
  }

  /// Creates the camera readout lines: the drawn camera's position and facing.
  ///
  /// A free camera adds its speed above and the actor's eye position below. Empty before the first frame.
  pub(crate) fn create_camera_lines(status: &GamePresentationStatus) -> Vec<String> {
    let Some(camera): Option<MovementCamera> = status.view.camera else {
      return Vec::new();
    };
    let flight: Option<&GameFreeFlight> = status.view.view_target.get_flight();
    let actor: Option<Vec3> = status.get_latest().map(|latest| latest.state.camera.position);
    let position: Vec3 = camera.position;
    let heading: MovementHeading = camera.get_heading();
    // Adding zero turns the negative zero of a level heading into zero.
    let mut lines: Vec<String> = vec![
      format!("x {:.1} y {:.1} z {:.1}", position.x, position.y, position.z),
      format!(
        "h {:.1}° p {:.1}°",
        heading.yaw.to_degrees() + 0.0,
        heading.pitch.to_degrees() + 0.0
      ),
    ];

    if let Some(flight) = flight {
      lines.insert(0, format!("Free camera · {} m/s", flight.get_speed()));

      if let Some(actor) = actor {
        lines.push(format!("actor x {:.1} y {:.1} z {:.1}", actor.x, actor.y, actor.z));
      }
    }

    lines
  }
}
