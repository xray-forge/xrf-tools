use std::time::Instant;

use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_movement::{MovementCamera, MovementHeading, MovementInputState};
use xrf_math::glam::Vec3;

use crate::developer::game_readout_lines::GameReadoutLines;
use crate::draw::game_debug_view::GameDebugView;
use crate::state::game_frame::GameFrame;
use crate::state::game_pause_reason::GamePauseReason;
use crate::view::game_free_flight::GameFreeFlight;

/// The frame of tick 4210 at nine in the morning.
fn frame() -> LoopFrame<GameFrame> {
  LoopFrame {
    tick: 4210,
    state: GameFrame {
      camera: MovementCamera::default(),
      placements: 0,
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      time_of_day: 9.0 * 3600.0,
      elapsed: 0,
      time_factor: 10.0,
      poses: Vec::new(),
    },
  }
}

#[test]
fn says_the_tick_and_pace_then_the_day_and_cycle_then_a_debug_view_in_that_order() {
  let paused: LoopPace = LoopPace::Paused {
    tick: 4210,
    holds: vec![GamePauseReason::DEVELOPER],
  };

  assert_eq!(
    GameReadoutLines::create_frame_lines(Some(&frame()), Some(&paused), Some("w_clear1"), GameDebugView::AiLinks),
    [
      "Tick 4210 · paused",
      "09:00 · w_clear1",
      "Debug view: AI map: missing links"
    ]
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(Some(&frame()), Some(&LoopPace::Running), None, GameDebugView::Final),
    ["Tick 4210", "09:00 · no weather"],
    "the normal picture says nothing of itself"
  );
  assert_eq!(
    GameReadoutLines::create_frame_lines(None, None, None, GameDebugView::Final),
    ["Starting"]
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
}

#[test]
fn says_the_view_and_while_a_free_camera_flies_its_speed_over_it_and_the_actor_under_it() {
  let camera: MovementCamera = MovementCamera::facing(Vec3::new(1.0, 2.0, 3.0), MovementHeading::default());
  let flight: GameFreeFlight = GameFreeFlight::new(camera, Instant::now());

  assert_eq!(
    GameReadoutLines::create_camera_lines(Some(camera), None, Some(Vec3::ZERO)),
    ["x 1.0 y 2.0 z 3.0", "h 0.0° p 0.0°"]
  );
  assert_eq!(
    GameReadoutLines::create_camera_lines(Some(camera), Some(&flight), Some(Vec3::new(4.0, 5.0, 6.0))),
    [
      "Free camera · 10 m/s",
      "x 1.0 y 2.0 z 3.0",
      "h 0.0° p 0.0°",
      "actor x 4.0 y 5.0 z 6.0"
    ]
  );
  assert!(GameReadoutLines::create_camera_lines(None, Some(&flight), None).is_empty());
}
