use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_movement::{MovementCamera, MovementHeading};
use xrf_math::glam::Vec3;

use crate::draw::game_debug_view::GameDebugView;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;
use crate::view::game_free_flight::GameFreeFlight;

/// The game's lines of the developer layer's readouts, in order: below the renderer's and the memory's, the frame
/// readout's tick and pace, the day and its cycle, and the debug view shown in place of the normal picture; and the
/// camera readout's view, with a free camera's speed over it and the actor's place under it. The one place their
/// wording and order are made, each read from where the game stands (`GamePresentationStatus`), as the status read and
/// a capture's metadata read it.
pub(crate) struct GameReadoutLines;

impl GameReadoutLines {
  /// What the frame readout says before the loop's first frame.
  const STARTING: &'static str = "Starting";

  /// What the day's line names while the game asked no weather cycle.
  const NO_WEATHER: &'static str = "no weather";

  /// The frame readout's game lines from `status`: its latest frame's tick with the loop's pace, the day with the
  /// cycle presentation asked, and the debug view shown: `Tick 4210 · paused`, `09:00 · w_clear1`, and
  /// `Debug view: Albedo` where one is shown, so neither a person nor a capture takes it for play. Before the first
  /// frame, `Starting` alone.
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

  /// The line of the latest `tick` and how the loop moves, by `pace`: `Tick 4210`, `Tick 4210 · paused` or
  /// `Tick 4203 · stepping to 4210`.
  pub(crate) fn create_tick_line(tick: u64, pace: Option<&LoopPace>) -> String {
    match pace {
      Some(LoopPace::Paused { .. }) => format!("Tick {tick} · paused"),
      Some(LoopPace::Stepping { until, .. }) => format!("Tick {tick} · stepping to {until}"),
      Some(LoopPace::Running) | None => format!("Tick {tick}"),
    }
  }

  /// The camera readout's lines from `status`: where the camera the view is drawn through stands and faces; while a
  /// free camera flies, its speed over them and where the actor's eyes stand in the latest frame under them. None
  /// before the loop's first frame.
  pub(crate) fn create_camera_lines(status: &GamePresentationStatus) -> Vec<String> {
    let Some(camera): Option<MovementCamera> = status.view.camera else {
      return Vec::new();
    };
    let flight: Option<&GameFreeFlight> = status.view.followed.get_flight();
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
