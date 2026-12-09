use std::time::Instant;

use xrf_collections::HashMap;

use crate::contract::overlay::render_overlay::RenderOverlay;
use crate::contract::viewport::render_viewport_event::RenderViewportEvent;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::host::render_event_sink::RenderEventSink;
use crate::host::world::feedback::render_scene_feedback::RenderSceneFeedback;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::host::world::view::render_view_frame::RenderViewFrame;
use crate::thread::render_thread::RenderThread;
use crate::viewport::render_viewport::RenderViewport;

const SCENE: RenderSceneId = RenderSceneId(1);
const OTHER: RenderSceneId = RenderSceneId(2);

struct Silent;

impl RenderEventSink for Silent {
  fn send(&self, _: RenderViewportEvent) -> bool {
    true
  }
}

/// A viewport asking to show `scene`, its skeleton drawn over it where `has_skeleton`.
fn asking(id: u32, scene: RenderSceneId, has_skeleton: bool) -> RenderViewport {
  let mut viewport: RenderViewport = RenderViewport::new(RenderViewportId(id), 1, Box::new(Silent), Instant::now());

  viewport.follow_world(RenderViewFrame {
    scene: Some(scene),
    ..RenderViewFrame::default()
  });

  if has_skeleton {
    viewport.set_overlays(
      vec![RenderOverlay::Skeleton {
        color: [1.0; 3],
        width: 1.0,
        is_depth_tested: false,
      }],
      Some(scene),
    );
  }

  viewport
}

#[test]
fn marks_a_scene_one_of_its_viewports_draws_the_skeletons_of() {
  let viewports: [RenderViewport; 3] = [asking(1, SCENE, false), asking(2, SCENE, true), asking(3, OTHER, false)];
  let mut feedback: HashMap<RenderSceneId, RenderSceneFeedback> = HashMap::from_iter([(
    OTHER,
    RenderSceneFeedback {
      has_stood_ready: true,
      ..RenderSceneFeedback::default()
    },
  )]);

  RenderThread::mark_skeletons(&mut feedback, &viewports);

  assert!(
    feedback[&SCENE].is_skeleton_drawn,
    "one viewport of two is enough, its scene not made yet"
  );
  assert!(!feedback[&OTHER].is_skeleton_drawn);
  assert!(feedback[&OTHER].has_stood_ready, "what the scene told is kept");
}
