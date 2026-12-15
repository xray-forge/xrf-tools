use std::sync::Arc;
use std::time::Instant;

use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopPace;
use xrf_game_movement::MovementCamera;
use xrf_game_state::GamePauseReason;
use xrf_game_state::fixtures::fixture_states::latest_frame;
use xrf_math::glam::Vec3;

use crate::tests::fixtures::{presentation_status, presentation_status_game};
use crate::tools::devtools::game_readout_lines::GameReadoutLines;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::view::game_free_flight::GameFreeFlight;
use crate::view::game_view_target::GameViewTarget;

/// Creates a status at tick 4210 at 9:00 with `sim_state`, `cycle` asked and `debug_view` shown.
fn stand_at_4210(sim_state: LoopPace, cycle: Option<&str>, debug_view: GameDebugView) -> GamePresentationStatus {
  let mut status: GamePresentationStatus = presentation_status(Some(GamePresentationStatusGame {
    sim_state,
    weather_cycle: cycle.map(str::to_owned),
    latest: Some(Arc::new(latest_frame(4210))),
    ..presentation_status_game()
  }));

  status.view.debug_view = debug_view;
  status
}

#[test]
fn says_the_tick_and_pace_then_the_day_and_cycle_then_a_debug_view_in_that_order() {
  let paused: LoopPace = LoopPace::Paused {
    tick: 4210,
    holds: vec![GamePauseReason::DEVELOPER],
  };

  assert_eq!(
    GameReadoutLines::create_frame_lines(&stand_at_4210(paused, Some("w_clear1"), GameDebugView::AiLinks)),
    [
      "Tick 4210 · paused",
      "09:00 · w_clear1",
      "Debug view: AI map: missing links"
    ]
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(&stand_at_4210(LoopPace::Running, None, GameDebugView::Final)),
    ["Tick 4210", "09:00 · no weather"],
    "the normal picture says nothing of itself"
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(&presentation_status(None)),
    ["Starting"]
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(&presentation_status(Some(presentation_status_game()))),
    ["Starting"],
    "a game before its first frame"
  );
}

#[test]
fn says_a_step_running_by_the_tick_it_holds_still_at() {
  let stepping: LoopPace = LoopPace::Stepping {
    until: 4300,
    holds: vec![GamePauseReason::DEVELOPER],
  };

  assert_eq!(
    GameReadoutLines::create_tick_line(4210, Some(&stepping)),
    "Tick 4210 · stepping to 4300"
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(&stand_at_4210(stepping, None, GameDebugView::Final))[0],
    "Tick 4210 · stepping to 4300"
  );
}

#[test]
fn says_the_view_and_while_a_free_camera_flies_its_speed_over_it_and_the_actor_under_it() {
  let camera: MovementCamera = MovementCamera::facing(Vec3::new(1.0, 2.0, 3.0), MovementHeading::default());
  let flight: GameFreeFlight = GameFreeFlight::new(camera, Instant::now());
  let mut on_actor: GamePresentationStatus = stand_at_4210(LoopPace::Running, None, GameDebugView::Final);

  on_actor.view.camera = Some(camera);

  assert_eq!(
    GameReadoutLines::create_camera_lines(&on_actor),
    ["x 1.0 y 2.0 z 3.0", "h 0.0° p 0.0°"]
  );

  let mut flying: GamePresentationStatus = on_actor;

  flying.view.view_target = GameViewTarget::FreeCamera(flight);

  assert_eq!(
    GameReadoutLines::create_camera_lines(&flying),
    [
      "Free camera · 10 m/s",
      "x 1.0 y 2.0 z 3.0",
      "h 0.0° p 0.0°",
      "actor x 0.0 y 0.0 z 0.0"
    ],
    "the actor where the latest frame stands it"
  );

  flying.view.camera = None;

  assert!(GameReadoutLines::create_camera_lines(&flying).is_empty());
}
