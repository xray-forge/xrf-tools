use std::time::Instant;

use xrf_collections::HashMap;
use xrf_math::glam::{Vec3, camera};
use xrf_renderer_contract::{
  CameraFrame, RenderCapture, RenderRect, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderViewFrame,
  RenderViewInput, RenderViewOptions, RenderViewportId, RenderViewportLayout, RenderWorld,
};

use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_workers::create_workers;
use crate::tests::thread::fixtures::{SIZE, START, VIEWPORT, WAIT, attach_viewport, capture};
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

/// World with no scene, whose camera looks down at the ground.
struct EmptyWorld;

impl RenderWorld for EmptyWorld {
  fn get_asked_scene(&self, _: RenderViewportId) -> Option<RenderSceneId> {
    None
  }

  fn advance_view(&mut self, _: RenderViewportId, _: RenderViewInput<'_>) -> RenderViewFrame {
    let position: Vec3 = Vec3::new(0.0, 3.0, 5.0);

    RenderViewFrame {
      camera: CameraFrame {
        position,
        view: camera::rh::view::look_at_mat4(position, Vec3::ZERO, Vec3::Y),
        ..CameraFrame::default()
      },
      ..RenderViewFrame::default()
    }
  }

  fn advance_scenes(
    &mut self,
    _: Instant,
    _: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame> {
    HashMap::default()
  }

  fn restart_scenes(&mut self) {}
}

fn is_black(capture: &RenderCapture) -> bool {
  capture
    .pixels
    .as_chunks::<4>()
    .0
    .iter()
    .all(|[red, green, blue, _]| (*red, *green, *blue) == (0, 0, 0))
}

#[test]
fn draws_the_grid_of_an_empty_viewport_only_when_asked() {
  if create_test_context("to draw an empty viewport on").is_none() {
    return;
  }

  let queue: RenderQueue = attach_viewport(EmptyWorld, create_workers());

  queue.send(RenderCommand::Layout {
    id: VIEWPORT,
    layout: RenderViewportLayout {
      rect: RenderRect {
        x: 0,
        y: 0,
        width: SIZE.0,
        height: SIZE.1,
      },
      scale: 1.0,
      ..RenderViewportLayout::default()
    },
  });

  assert!(
    is_black(&capture(&queue, START).expect("a frame captured")),
    "an empty viewport shows the window's clear colour by default"
  );

  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.show.is_grid_visible = true;
  queue.send(RenderCommand::Options {
    id: VIEWPORT,
    options: Box::new(options),
  });

  assert!(
    !is_black(&capture(&queue, WAIT).expect("a frame captured")),
    "the grid is drawn once asked for"
  );

  queue.stop(WAIT);
}
