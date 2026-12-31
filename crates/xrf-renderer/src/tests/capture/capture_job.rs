use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use xrf_renderer_contract::{
  RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING, RenderMapCapture, RenderObjectCapture, RenderObjectLook, RenderRect,
  RenderSceneId, RenderViewportId,
};

use crate::capture::capture_event::CaptureEvent;
use crate::capture::capture_job::CaptureJob;
use crate::capture::capture_plan::CapturePlan;
use crate::capture::capture_shot::CaptureShot;
use crate::capture::object::object_shot::ObjectShot;
use crate::context::gpu_context::GpuContext;
use crate::frame::readback::frame_capture::FrameCapture;
use crate::frame::readback::pool::readback_pool::ReadbackPool;
use crate::frame::view_id::ViewId;
use crate::pass::view::view_binding::ViewBinding;
use crate::tests::support::test_context::{create_test_context, wait_for_readbacks};
use crate::tests::support::test_window::NullEventSink;
use crate::view::scene_view::SceneView;
use crate::viewport::render_viewport::RenderViewport;

const SETTLE_FRAMES: u32 = 2;

fn capture() -> RenderObjectCapture {
  RenderObjectCapture {
    center: [0.0; 3],
    radius: 1.0,
    yaw: 0.0,
    pitch: 0.0,
    roll: 0.0,
    field_of_view: 0.0,
    time: 2.5,
    width: 64,
    height: 32,
    margin: 0.0,
    supersampling: 1,
    settle_frames: SETTLE_FRAMES,
    texture_filtering: RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING,
    look: RenderObjectLook::default(),
  }
}

fn start(scene: RenderSceneId) -> (CaptureJob, Receiver<CaptureEvent>) {
  let (events, receiver) = channel();
  let plan: CapturePlan = CapturePlan::new_object(capture(), 16_384).expect("the object can be drawn");

  (CaptureJob::new(plan, scene, events), receiver)
}

fn create_target(job: &CaptureJob, context: &GpuContext, format: wgpu::TextureFormat) -> wgpu::Texture {
  let (width, height): (u32, u32) = job.get_drawn_shot().expect("a shot is drawn").get_drawn_size();

  context.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("capture frame"),
    size: wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format,
    usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::RENDER_ATTACHMENT,
    view_formats: &[],
    texture_binding_view_dimension: None,
  })
}

fn draw_frame(job: &mut CaptureJob, context: &GpuContext, is_covered: bool) {
  let picture: wgpu::Texture = create_target(job, context, wgpu::TextureFormat::Rgba8Unorm);
  let depth: wgpu::Texture = create_target(job, context, wgpu::TextureFormat::Depth32Float);
  let rect: RenderRect = RenderRect {
    x: 0,
    y: 0,
    width: picture.width(),
    height: picture.height(),
  };
  let pool: ReadbackPool = ReadbackPool::new(context.device.clone());
  let kept: Option<FrameCapture> = job.is_kept_frame().then(|| {
    FrameCapture::new(&pool, picture.format(), rect, 0)
      .expect("a capture reads the format")
      .with_coverage(&pool)
  });
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
      view: &picture.create_view(&Default::default()),
      depth_slice: None,
      resolve_target: None,
      ops: wgpu::Operations {
        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        store: wgpu::StoreOp::Store,
      },
    })],
    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
      view: &depth.create_view(&Default::default()),
      depth_ops: Some(wgpu::Operations {
        load: wgpu::LoadOp::Clear(if is_covered { 0.5 } else { 0.0 }),
        store: wgpu::StoreOp::Store,
      }),
      stencil_ops: None,
    }),
    ..Default::default()
  });

  if let Some(kept) = &kept {
    kept.encode(&mut encoder, &picture);
    kept
      .get_coverage_copy()
      .expect("a map tile's shot reads its coverage")
      .encode(&mut encoder, &depth, wgpu::TextureAspect::DepthOnly);
  }

  context.queue.submit([encoder.finish()]);
  job.advance(kept);
  wait_for_readbacks(context);
  job.poll();
}

#[test]
fn fits_an_objects_shot_by_the_view_it_drew_first() {
  let Some(context) = create_test_context("to read a capture back") else {
    return;
  };
  let (mut job, events) = start(RenderSceneId(1));

  assert_eq!(job.get_held_time(), Duration::from_millis(2_500));

  let framing: CaptureShot = job.get_drawn_shot().expect("the framing view is drawn");

  assert_eq!(
    framing.get_drawn_size(),
    (ObjectShot::FRAMING_PIXELS, ObjectShot::FRAMING_PIXELS)
  );

  draw_frame(&mut job, &context, true);

  // What was seen fills the framing view, so the picture is as high as the view and twice as wide.
  let Some(CaptureShot::Object(shot)) = job.get_drawn_shot() else {
    panic!("the picture is drawn next");
  };

  assert_eq!(shot.get_drawn_size(), (64, 32));
  assert_eq!(shot.frame.size.to_array(), [4.0, 2.0]);
  assert_eq!(job.get_held_time(), Duration::from_millis(2_500));

  for _ in 0..SETTLE_FRAMES {
    draw_frame(&mut job, &context, true);
  }

  let events: Vec<CaptureEvent> = events
    .try_iter()
    .filter(|event| !matches!(event, CaptureEvent::Running))
    .collect();

  assert!(job.is_ended());
  assert!(
    matches!(
      &events[..],
      [
        CaptureEvent::Progress { drawn: 0, total: 1 },
        CaptureEvent::Progress { drawn: 1, total: 1 },
        CaptureEvent::Shot {
          shot: CaptureShot::Object(_),
          ..
        },
        CaptureEvent::Finished,
      ]
    ),
    "the framing view is no shot of its own"
  );
}

#[test]
fn stops_where_the_framing_view_shows_nothing() {
  let Some(context) = create_test_context("to read a capture back") else {
    return;
  };
  let (mut job, events) = start(RenderSceneId(1));

  draw_frame(&mut job, &context, false);

  assert!(job.is_ended());
  assert!(matches!(events.try_iter().last(), Some(CaptureEvent::Stopped { .. })));
}

// A map is asked for as soon as its level is shown, so it meters and draws only once the level is whole.
#[test]
fn a_map_is_starting_until_its_exposure_is_metered() {
  let (mut job, _events) = start_map();

  assert!(job.is_starting());
  assert_eq!(job.get_held_time(), Duration::ZERO, "every map shows the same waves");

  while job.is_metering() {
    assert!(job.is_starting());
    job.advance(None);
  }

  assert!(!job.is_starting(), "its tiles are drawn of a level already waited for");
}

// It draws nothing while its level loads, so only this tells it that nobody waits for the map any more.
#[test]
fn a_map_that_waits_for_its_level_ends_with_its_caller() {
  let (mut job, events) = start_map();

  job.poll();
  assert!(!job.is_ended());

  drop(events);
  job.poll();
  assert!(job.is_ended());
}

fn start_map() -> (CaptureJob, Receiver<CaptureEvent>) {
  let (events, receiver) = channel();
  let plan: CapturePlan = CapturePlan::new_map(
    RenderMapCapture {
      min_x: 0.0,
      min_z: 0.0,
      max_x: 100.0,
      max_z: 100.0,
      bottom: -10.0,
      top: 10.0,
      width: 64,
      height: 64,
      supersampling: 1,
      settle_frames: SETTLE_FRAMES,
      is_grassed: false,
    },
    16_384,
  )
  .expect("the map can be drawn");

  (CaptureJob::new(plan, RenderSceneId(1), events), receiver)
}

// A model is requested before it is shown, while the one before is drawn; its capture outlives only that.
#[test]
fn waits_for_its_scene_and_ends_with_it() {
  let Some(context) = create_test_context("to show a scene") else {
    return;
  };
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(&context.device);
  let create_view = || Box::new(SceneView::new(&context.device, &context.queue, &layout));
  let (before, asked, after): (RenderSceneId, RenderSceneId, RenderSceneId) =
    (RenderSceneId(1), RenderSceneId(2), RenderSceneId(3));
  let mut viewport: RenderViewport =
    RenderViewport::new(RenderViewportId(1), 1, Box::new(NullEventSink), Instant::now());
  let (job, events) = start(asked);

  viewport.show(before, create_view());
  viewport.start_capture(job);

  assert_eq!(viewport.get_held_time(), None, "its scene is yet to be shown");

  viewport.show(asked, create_view());

  assert!(viewport.is_capturing());
  assert_eq!(viewport.get_held_time(), Some(Duration::from_millis(2_500)));

  // The view is drawn beside the capture's, each as its own part of the frame graph.
  let [own, captured]: [ViewId; 2] = [ViewId::Own(viewport.get_id()), ViewId::Capture(viewport.get_id())];

  assert!(viewport.is_drawing_own_picture());
  assert!(viewport.get_view_mut(own).is_some());
  assert!(
    viewport.get_view_mut(captured).is_none(),
    "made by its first frame, never the viewport's own"
  );
  assert_ne!(own.get_graph_owner(), captured.get_graph_owner());

  viewport.show(after, create_view());

  assert!(!viewport.is_capturing());
  assert!(matches!(events.try_iter().last(), Some(CaptureEvent::Stopped { .. })));
}
