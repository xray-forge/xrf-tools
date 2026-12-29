use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_env_flags::SwitchFlag;
use xrf_error::XrfResult;
use xrf_material::XraySurfaceDescriptor;
use xrf_math::glam::{Mat4, Vec3, camera};
use xrf_renderer_contract::{
  CameraFrame, CameraJump, CameraJumps, LevelPart, LevelParts, LibraryLocator, RenderAssetSource, RenderCapture,
  RenderCaptureCopy, RenderFrameRate, RenderHelperIcon, RenderHelperObject, RenderHelperOptions, RenderHelperShape,
  RenderLevelHelpers, RenderLevelHit, RenderLevelPart, RenderLevelSource, RenderPageBackdrop, RenderPagePlane,
  RenderPick, RenderRect, RenderSceneFeedback, RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderSettings,
  RenderStreamingProgress, RenderViewFrame, RenderViewInput, RenderViewOptions, RenderViewportId, RenderViewportLayout,
  RenderWorld, StaticSector,
};
use xrf_renderer_core::ProxyAllocator;
use xrf_streaming::LoadWorkers;

use crate::context::gpu_context::GpuContext;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_libraries::checkout_dxc;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_window::{OffscreenWindow, Unheard};
use crate::tests::support::test_workers::create_workers;
use crate::thread::queue::render_command::RenderCommand;
use crate::thread::queue::render_queue::RenderQueue;

pub(super) const VIEWPORT: RenderViewportId = RenderViewportId(1);
const SCENE: RenderSceneId = RenderSceneId(1);
pub(super) const SIZE: (u32, u32) = OffscreenWindow::SIZE;
const HELPER: u32 = 7;

/// Longer than all pipelines take to compile on a driver without a cache.
pub(super) const START: Duration = Duration::from_secs(180);

/// Longer than any frame takes once the GPU runs.
pub(super) const WAIT: Duration = Duration::from_secs(30);

/// Libraries a test's GPU starts with.
struct CheckoutLibraries;

impl LibraryLocator for CheckoutLibraries {
  fn locate_library(&self, file: &str) -> Option<PathBuf> {
    (file == GpuContext::DXC_LIBRARY).then(checkout_dxc).flatten()
  }
}

/// Level of one sector without textures.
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

/// World of one level whose sector and the helper above it are posted on its first frame, seen from one side and, once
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

/// Runs the ignored test at `path`, a `module_path!` with the test's name, in a process of its own with the switches
/// in `off` turned off.
///
/// # Panics
///
/// Panics with the process's output when the test does not pass or the process crashes.
#[track_caller]
pub(super) fn run_in_own_process(path: &str, off: &[SwitchFlag]) {
  let (_, test): (&str, &str) = path.split_once("::").expect("a path within the crate");
  let output: Output = Command::new(std::env::current_exe().expect("this executable"))
    .args([test, "--exact", "--ignored", "--test-threads=1"])
    .envs(off.iter().map(|switch| (switch.name, "0")))
    .output()
    .expect("the child test runs");
  let told: String = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  );

  assert!(
    output.status.success() && told.contains("1 passed"),
    "{}: {told}",
    output.status
  );
}

/// Lays the viewport out over the window's first `width` pixels, with the page painting the rest.
pub(super) fn lay_out(queue: &RenderQueue, width: u32) {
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
pub(super) fn capture(queue: &RenderQueue, wait: Duration) -> XrfResult<RenderCapture> {
  let (reply, answer): (Sender<XrfResult<RenderCaptureCopy>>, Receiver<_>) = channel();

  queue.send(RenderCommand::Capture { id: VIEWPORT, reply });

  answer
    .recv_timeout(wait)
    .expect("an answer")
    .and_then(RenderCaptureCopy::read)
}

/// Waits until the level's helper stands under the viewport's centre, since frames are drawn while a loader builds it.
///
/// # Panics
///
/// Panics when it does not stand within `WAIT`.
pub(super) fn wait_for_helper(queue: &RenderQueue) {
  let asked: Instant = Instant::now();

  while !matches!(pick(queue), Some(RenderLevelHit::Helper { object: HELPER, .. })) {
    assert!(asked.elapsed() < WAIT, "The level's helper does not stand");
  }
}

/// Returns what is under the viewport's centre.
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

/// Creates a queue drawing `world` on `workers` in an offscreen window, whose viewport is not laid out yet.
pub(super) fn attach_viewport(world: impl RenderWorld + 'static, workers: LoadWorkers) -> RenderQueue {
  attach_queue(RenderQueue::new(
    workers,
    Arc::new(CheckoutLibraries),
    Arc::new(Mutex::new(world)),
  ))
}

fn attach_queue(queue: RenderQueue) -> RenderQueue {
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

  queue
}

/// Creates a queue drawing the world's viewport whole, with its helper shown, cut to its other side once `is_cut`.
pub(super) fn open_viewport(is_cut: Arc<AtomicBool>) -> RenderQueue {
  open_viewport_with(is_cut, |queue| queue)
}

/// Does as [`open_viewport`], with the queue as `prepare` makes it before its first command.
pub(super) fn open_viewport_with(
  is_cut: Arc<AtomicBool>,
  prepare: impl FnOnce(RenderQueue) -> RenderQueue,
) -> RenderQueue {
  let workers: LoadWorkers = create_workers();
  let world: SectorWorld = SectorWorld {
    opened: None,
    is_cut,
    workers: workers.clone(),
  };
  let queue: RenderQueue = attach_queue(prepare(RenderQueue::new(
    workers,
    Arc::new(CheckoutLibraries),
    Arc::new(Mutex::new(world)),
  )));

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

  queue
}
