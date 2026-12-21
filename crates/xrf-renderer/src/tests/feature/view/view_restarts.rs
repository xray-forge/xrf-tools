use xrf_renderer_contract::{RenderReflectionMode, RenderReflectionSettings, RenderViewOptions};

use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::targets::previous_frame::PreviousFrame;
use crate::frame::targets::view_targets::ViewTargets;
use crate::tests::support::test_context::create_test_context;

const SIZE: (u32, u32) = (64, 48);

fn screen_space_trace() -> ReflectionTrace {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.features.reflections = RenderReflectionSettings {
    mode: RenderReflectionMode::ScreenSpace,
    ..RenderReflectionSettings::default()
  };

  ReflectionTrace::new(&options).expect("the screen-space reflections trace")
}

// A cut keeps the noise turning; only a motion restart resets it.
#[test]
fn a_cut_and_a_restart_leave_the_reflections_nothing_of_the_place_before() {
  let Some(context) = create_test_context("to hold the reflections' history") else {
    return;
  };
  let device: &wgpu::Device = &context.device;
  let mut history: ReflectionHistory = ReflectionHistory::new(device, screen_space_trace(), SIZE);
  let mut targets: ViewTargets = ViewTargets::new(device, SIZE.0, SIZE.1);

  targets.fit_previous(device, true);

  assert!(!targets.has_previous(), "no frame was drawn yet");

  for _ in 0..3 {
    history.swap();
    targets.end_frame();
  }

  assert!(history.has_history() && targets.has_previous());
  assert_eq!(history.frame, 3);

  history.restart(ViewRestart::Cut);
  targets.invalidate_previous();

  assert!(
    !history.has_history(),
    "a cut reads no denoised frame of the place before"
  );
  assert!(!targets.has_previous(), "a cut reads no scene kept of the place before");
  assert_eq!(history.frame, 3, "a cut turns the noise on");

  history.swap();
  history.restart(ViewRestart::Motion);

  assert!(!history.has_history());
  assert_eq!(history.frame, 0, "a restart turns the noise from none");
}

// The scene and depth a frame drew are read by the next in place, and the two they were traded for are drawn into.
#[test]
fn a_view_draws_into_two_scenes_and_depths_in_turn_while_a_pass_reads_the_frame_before() {
  let Some(context) = create_test_context("to hold a view's targets") else {
    return;
  };
  let mut targets: ViewTargets = ViewTargets::new(&context.device, SIZE.0, SIZE.1);
  let drawn: [wgpu::TextureView; 2] = [targets.scene.clone(), targets.depth.clone()];

  targets.end_frame();

  assert_eq!(
    [&targets.scene, &targets.depth],
    [&drawn[0], &drawn[1]],
    "no pass reads it"
  );

  targets.fit_previous(&context.device, true);
  targets.end_frame();

  let previous: &PreviousFrame = targets.previous.as_ref().expect("the frame before is kept");

  assert_eq!([&previous.scene, &previous.depth], [&drawn[0], &drawn[1]]);
  assert_ne!(targets.scene, drawn[0]);

  targets.end_frame();

  assert_eq!([&targets.scene, &targets.depth], [&drawn[0], &drawn[1]]);

  targets.fit_previous(&context.device, false);

  assert!(targets.previous.is_none(), "let go once nothing reads it");
}
