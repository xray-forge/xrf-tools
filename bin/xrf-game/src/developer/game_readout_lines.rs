use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_movement::{MovementCamera, MovementHeading};
use xrf_math::glam::Vec3;

use crate::draw::game_debug_view::GameDebugView;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;
use crate::view::game_free_flight::GameFreeFlight;

/// Game lines of the developer readouts: tick and pace, day and cycle, and debug view under the frame readout; camera
/// view, free camera speed and actor place in the camera readout. Their only source of wording and order, read from
/// `GamePresentationStatus` as the status read and capture metadata do.
pub(crate) struct GameReadoutLines;

impl GameReadoutLines {
  /// Frame readout before the first loop frame.
  const STARTING: &'static str = "Starting";

  /// Day line text when no weather cycle was asked for.
  const NO_WEATHER: &'static str = "no weather";

  /// Creates frame readout lines from `status`: `Tick 4210 · paused`, `09:00 · w_clear1`, and `Debug view: Albedo` when
  /// shown, so no one mistakes it for play. Before the first frame, `Starting` alone.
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

  /// Creates the tick line from `tick` and `pace`: `Tick 4210`, `Tick 4210 · paused` or `Tick 4203 · stepping to 4210`.
  pub(crate) fn create_tick_line(tick: u64, pace: Option<&LoopPace>) -> String {
    match pace {
      Some(LoopPace::Paused { .. }) => format!("Tick {tick} · paused"),
      Some(LoopPace::Stepping { until, .. }) => format!("Tick {tick} · stepping to {until}"),
      Some(LoopPace::Running) | None => format!("Tick {tick}"),
    }
  }

  /// Creates camera readout lines from `status`: the drawn camera's position and facing, plus free camera speed above
  /// and the actor's eye position below while flying. Empty before the first frame.
  pub(crate) fn create_camera_lines(status: &GamePresentationStatus) -> Vec<String> {
    let Some(camera): Option<MovementCamera> = status.view.camera else {
      return Vec::new();
    };
    let flight: Option<&GameFreeFlight> = status.view.view_target.get_flight();
    let actor: Option<Vec3> = status.get_latest().map(|latest| latest.state.camera.position);
    let position: Vec3 = camera.position;
    let heading: MovementHeading = camera.get_heading();
    // Adding zero turns a negative zero, as a level heading reads back, into the zero a person expects.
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
