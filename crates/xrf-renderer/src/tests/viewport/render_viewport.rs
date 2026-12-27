use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderEventSink, RenderSceneId, RenderViewportEvent, RenderViewportId};

use crate::pass::view::view_binding::ViewBinding;
use crate::tests::support::test_context::create_test_context;
use crate::view::scene_view::SceneView;
use crate::viewport::render_viewport::RenderViewport;

struct Silent;

impl RenderEventSink for Silent {
  fn send(&self, _: RenderViewportEvent) -> bool {
    true
  }
}

// Between two levels no scene is shown, and the view's targets are kept for the next one. A viewport left without a
// scene, or short of memory, frees them.
#[test]
fn keeps_its_view_between_scenes_for_a_while() {
  let Some(context) = create_test_context("to hold a view") else {
    return;
  };
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(&context.device);
  let create_view = || Box::new(SceneView::new(&context.device, &context.queue, &layout));
  let now: Instant = Instant::now();
  let mut viewport: RenderViewport = RenderViewport::new(RenderViewportId(1), 1, Box::new(Silent), now);

  viewport.rest(create_view(), now);
  assert!(!viewport.is_resting(), "it showed no scene");

  viewport.show(RenderSceneId(1), create_view());
  assert!(!viewport.is_resting());

  viewport.rest(create_view(), now);
  viewport.sweep_resting(now + Duration::from_secs(30), false);
  assert!(viewport.is_resting(), "a level takes that long to load");

  viewport.show(RenderSceneId(2), create_view());
  assert!(!viewport.is_resting(), "taken by the next scene");

  viewport.rest(create_view(), now);
  viewport.sweep_resting(now + Duration::from_secs(60), false);
  assert!(!viewport.is_resting(), "left without a scene");

  viewport.show(RenderSceneId(3), create_view());
  viewport.rest(create_view(), now);
  viewport.sweep_resting(now, true);
  assert!(!viewport.is_resting(), "short of memory");
}
