use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_renderer_contract::{
  CameraFrame, CameraJump, CameraJumps, LevelPart, LevelParts, LibraryLocator, RenderAssetSource, RenderCapture,
  RenderCaptureCopy, RenderFrameRate, RenderFrameReport, RenderHelperIcon, RenderHelperObject, RenderHelperOptions,
  RenderHelperShape, RenderLevelHelpers, RenderLevelHit, RenderLevelPart, RenderLevelSource, RenderPageBackdrop,
  RenderPagePlane, RenderPick, RenderRect, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderSceneUpdate,
  RenderScreenshot, RenderSettings, RenderStreamingProgress, RenderViewFrame, RenderViewInput, RenderViewOptions,
  RenderViewportId, RenderViewportLayout, RenderWorld, StaticSector,
};
use xrf_renderer_core::ProxyAllocator;
use xrf_streaming::LoadWorkers;

use crate::capture::record::record_event::RecordEvent;
use crate::context::gpu_context::GpuContext;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_libraries::checkout_dxc;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_window::{OffscreenWindow, Unheard};
use crate::tests::support::test_workers::create_workers;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

const VIEWPORT: RenderViewportId = RenderViewportId(1);
const SCENE: RenderSceneId = RenderSceneId(1);
const SIZE: (u32, u32) = OffscreenWindow::SIZE;
const HELPER: u32 = 7;

/// Longer than every pipeline takes to compile on a driver that keeps none.
const START: Duration = Duration::from_secs(180);

/// Longer than any frame's answer takes once the GPU runs.
const WAIT: Duration = Duration::from_secs(30);

/// The libraries a test's GPU starts with.
struct CheckoutLibraries;

impl LibraryLocator for CheckoutLibraries {
  fn locate_library(&self, file: &str) -> Option<PathBuf> {
    (file == GpuContext::DXC_LIBRARY).then(checkout_dxc).flatten()
  }
}

/// A level of one sector without textures.
struct SectorSource;

impl RenderAssetSource for SectorSource {
  fn get_texture_scope(&self, reference: &str) -> &str {
    EmptySource.get_texture_scope(reference)
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    EmptySource.read_texture(reference)
  }
}

impl RenderLevelSource for SectorSource {
  fn get_sector_count(&self) -> u32 {
    1
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

/// A world of one level, its sector and a helper above it posted on its first frame, seen from one side and, once
/// cut, from the other.
struct SectorWorld {
  opened: Option<Instant>,
  is_cut: Arc<AtomicBool>,
  workers: LoadWorkers,
}

impl SectorWorld {
  fn list_updates() -> Vec<RenderSceneUpdate> {
    vec![
      RenderSceneUpdate::AddSector {
        handle: ProxyAllocator::new().allocate(),
        sector: Box::new(StaticSector::from(create_sector(0))),
      },
      RenderSceneUpdate::SetPart(RenderLevelPart::Helpers(RenderLevelHelpers {
        objects: vec![RenderHelperObject {
          id: HELPER,
          kind: 0,
          color: [1.0, 1.0, 1.0],
          draw_distance: 100.0,
          transform: Mat4::IDENTITY.to_cols_array(),
          shapes: vec![
            RenderHelperShape::Icon {
              center: [0.0, 0.0, 0.0],
              icon: RenderHelperIcon::Light,
            },
            RenderHelperShape::Sphere {
              center: [0.0, 0.0, 0.0],
              radius: 1.0,
            },
          ],
          motion: None,
        }],
      })),
    ]
  }
}

impl RenderWorld for SectorWorld {
  fn get_asked_scene(&self, _: RenderViewportId) -> Option<RenderSceneId> {
    Some(SCENE)
  }

  fn advance_view(&mut self, _: RenderViewportId, _: RenderViewInput<'_>) -> RenderViewFrame {
    let mut jumps: CameraJumps = CameraJumps::default();
    let mut position: Vec3 = Vec3::new(0.0, 3.0, 5.0);

    if self.is_cut.load(Ordering::Acquire) {
      jumps.count(CameraJump::Cut);
      position = Vec3::new(0.0, 3.0, -5.0);
    }

    RenderViewFrame {
      scene: Some(SCENE),
      camera: CameraFrame {
        position,
        view: camera::rh::view::look_at_mat4(position, Vec3::ZERO, Vec3::Y),
        jumps,
        ..CameraFrame::default()
      },
      ..RenderViewFrame::default()
    }
  }

  fn advance_scenes(
    &mut self,
    now: Instant,
    _: HashMap<RenderSceneId, RenderSceneFeedback>,
  ) -> HashMap<RenderSceneId, RenderSceneFrame> {
    let updates: Vec<RenderSceneUpdate> = match self.opened {
      Some(_) => Vec::new(),
      None => Self::list_updates(),
    };
    let opened: Instant = *self.opened.get_or_insert(now);
    let played: Duration = now.duration_since(opened);

    HashMap::from_iter([(
      SCENE,
      RenderSceneFrame {
        source: Arc::new(SectorSource),
        workers: self.workers.clone(),
        opened,
        level_time: played,
        engine_time: played,
        driver: Some(VIEWPORT),
        is_released: false,
        updates,
        streaming: RenderStreamingProgress {
          sectors: 1,
          sectors_total: 1,
          done: LevelPart::LOADED.into_iter().fold(LevelParts::NONE, LevelParts::with),
          ..RenderStreamingProgress::default()
        },
        skeleton_segments: Arc::default(),
        gust: Default::default(),
        campfire_shares: HashMap::default(),
        slow_zones: Default::default(),
        is_detector_hidden_lit: false,
        motions: HashMap::default(),
        camera_hemi: None,
        sounding: Vec::new(),
        grass_benders: Vec::new(),
        is_covered: false,
      },
    )])
  }

  fn restart_scenes(&mut self) {
    self.opened = None;
  }
}

/// Lays the viewport out over the window's first `width` pixels, the page painting the rest where it leaves any.
fn lay_out(queue: &RenderQueue, width: u32) {
  let plane = |width: u32| RenderPagePlane {
    rect: RenderRect {
      x: 0,
      y: 0,
      width,
      height: SIZE.1,
    },
    ..RenderPagePlane::default()
  };

  queue.send(RenderCommand::Layout {
    id: VIEWPORT,
    layout: RenderViewportLayout {
      rect: plane(width).rect,
      scale: 1.0,
      backdrop: RenderPageBackdrop {
        planes: vec![plane(SIZE.0), plane(width)],
        gradient: None,
      },
    },
  });
}

/// Reads the viewport's next frame back.
fn capture(queue: &RenderQueue, wait: Duration) -> RenderCapture {
  let (reply, answer): (Sender<XrfResult<RenderCaptureCopy>>, Receiver<_>) = channel();

  queue.send(RenderCommand::Capture { id: VIEWPORT, reply });

  answer
    .recv_timeout(wait)
    .expect("an answer")
    .and_then(RenderCaptureCopy::read)
    .expect("a frame captured")
}

/// Reads the viewport's next frame back drawn apart, its helpers over it.
fn screenshot(queue: &RenderQueue, wait: Duration) -> RenderCapture {
  let (reply, answer): (Sender<XrfResult<RenderCaptureCopy>>, Receiver<_>) = channel();

  queue.send(RenderCommand::Screenshot {
    id: VIEWPORT,
    screenshot: RenderScreenshot { is_helped: true },
    reply,
  });

  answer
    .recv_timeout(wait)
    .expect("an answer")
    .and_then(RenderCaptureCopy::read)
    .expect("a frame captured")
}

/// What is under the viewport's centre.
fn pick(queue: &RenderQueue) -> Option<RenderLevelHit> {
  let (reply, answer): (Sender<XrfResult<RenderPick>>, Receiver<_>) = channel();

  queue.send(RenderCommand::Pick {
    id: VIEWPORT,
    x: SIZE.0 as f32 / 2.0,
    y: SIZE.1 as f32 / 2.0,
    is_through: false,
    reply,
  });

  answer.recv_timeout(WAIT).expect("an answer").expect("a pick read").hit
}

/// The viewport's report of its frames up to now: the first made after the ask.
fn describe_frame(queue: &RenderQueue) -> RenderFrameReport {
  let ask = || -> Option<RenderFrameReport> {
    let (reply, answer): (Sender<Option<RenderFrameReport>>, Receiver<_>) = channel();

    queue.send(RenderCommand::DescribeFrame { id: VIEWPORT, reply });

    answer.recv_timeout(WAIT).expect("an answer")
  };
  let before: Option<RenderFrameReport> = ask();
  let asked: Instant = Instant::now();

  while asked.elapsed() < WAIT {
    match ask() {
      Some(report) if before.as_ref() != Some(&report) => return report,
      _ => std::thread::sleep(Duration::from_millis(10)),
    }
  }

  panic!("No frame was reported");
}

// A pipeline made once frames are drawn stalls the frame that first asks for it.
#[test]
fn makes_no_pipeline_once_its_first_frame_is_drawn() {
  if create_test_context("to draw frames on").is_none() {
    return;
  }

  let is_cut: Arc<AtomicBool> = Arc::default();
  let workers: LoadWorkers = create_workers();
  let queue: RenderQueue = RenderQueue::new(
    workers.clone(),
    Arc::new(CheckoutLibraries),
    Arc::new(Mutex::new(SectorWorld {
      opened: None,
      is_cut: Arc::clone(&is_cut),
      workers,
    })),
  );

  queue.send(RenderCommand::Settings {
    settings: RenderSettings {
      frame_rate: RenderFrameRate {
        is_vsync: false,
        ..RenderFrameRate::default()
      },
      ..RenderSettings::default()
    },
  });
  queue.send(RenderCommand::Attach {
    id: VIEWPORT,
    host: Arc::new(OffscreenWindow),
    sink: Box::new(Unheard),
  });
  queue.send(RenderCommand::Options {
    id: VIEWPORT,
    options: Box::new(RenderViewOptions {
      helpers: RenderHelperOptions {
        is_shown: true,
        kinds: 1,
        ..RenderHelperOptions::default()
      },
      ..RenderViewOptions::default()
    }),
  });
  lay_out(&queue, SIZE.0);

  let shown: RenderCapture = capture(&queue, START);

  assert_eq!((shown.width, shown.height), SIZE);
  assert!(
    matches!(pick(&queue), Some(RenderLevelHit::Helper { object: HELPER, .. })),
    "the helper stands over the sector"
  );

  let shot: RenderCapture = screenshot(&queue, WAIT);

  assert_eq!((shot.width, shot.height), SIZE);
  assert!(
    shot.pixels.as_chunks::<4>().0.iter().all(|texel| texel[3] == u8::MAX),
    "a screenshot reads opaque as copied, its helpers composited over the frame"
  );

  is_cut.store(true, Ordering::Release);
  capture(&queue, WAIT);

  lay_out(&queue, SIZE.0 / 2);
  assert_eq!(capture(&queue, WAIT).width, SIZE.0 / 2);

  let (events, recorded): (Sender<RecordEvent>, Receiver<RecordEvent>) = channel();

  queue.send(RenderCommand::Record {
    id: VIEWPORT,
    size: (SIZE.0 / 4, SIZE.1 / 2),
    events,
  });

  assert!(matches!(recorded.recv_timeout(WAIT), Ok(RecordEvent::Frame(_))));

  drop(recorded);

  assert_eq!(describe_frame(&queue).late_pipelines, 0);

  queue.stop(WAIT);
}
