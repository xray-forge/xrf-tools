use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution, RenderShadowSettings};

use crate::context::gpu_context::GpuContext;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_time::at;

const PROBE: RenderReflectionProbeResolution = RenderReflectionProbeResolution::R256;

/// A cube over an empty scene, and what each of its frames is granted by.
struct ProbedScene<'a> {
  device: &'a wgpu::Device,
  statics: StaticScene,
  culls: ShadowCulls,
  cube: ReflectionProbeCube,
}

impl<'a> ProbedScene<'a> {
  fn new(context: &'a GpuContext) -> Self {
    let device: &wgpu::Device = &context.device;

    Self {
      device,
      statics: StaticScene::new(device, &context.queue),
      culls: ShadowCulls::new(device),
      cube: ReflectionProbeCube::new(device, &ViewBinding::create_layout(device)),
    }
  }

  /// A frame with no time to spare, seen from `position`.
  fn frame(&mut self, position: Vec3) {
    let Self {
      device,
      statics,
      culls,
      cube,
    } = self;
    let camera: CameraView = CameraView::new(
      position,
      glam::camera::rh::view::look_at_mat4(position, position + Vec3::Z, Vec3::Y),
      60.0,
      1.0,
      0.1,
      1000.0,
    );
    let settings: RenderShadowSettings = RenderShadowSettings::default();
    let shadow: ShadowFrame<'_> = ShadowFrame {
      scene: statics,
      camera: &camera,
      settings: &settings,
      sun_direction: Vec3::NEG_Y,
      foliage_strength: 1.0,
      is_sunlit: true,
      switches: Vec4::ONE,
      sway: ShadowSway {
        amplitude: 0.0,
        reach: 0.0,
        time: at(0.0),
        places: &[],
      },
      casters: &[],
    };
    let mut scheduler: TimeSliceScheduler = TimeSliceScheduler::new();
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    scheduler.begin(0.0, &[], &[]);
    cube.offer(device, &shadow, PROBE, &mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    cube.commit(&mut encoder, &shadow, PROBE, (&scheduler, culls));
  }

  /// The faces last drawn from `position`.
  fn count_drawn_from(&self, position: Vec3) -> usize {
    let drawn: [Option<Vec3>; 6] = self.cube.list_drawn_from();

    drawn.iter().filter(|it| **it == Some(position)).count()
  }
}

// A cube draws every face on its first frame. A camera that jumped redraws the faces band by band, each in its turn, on
// a frame with no time to spare; after a cut every face is drawn whole again from where it stands, all six that frame.
#[test]
fn draws_every_face_again_from_where_the_camera_cut_to() {
  let Some(context) = create_test_context("to hold the reflection probe's faces") else {
    return;
  };
  let there: Vec3 = Vec3::new(40.0, 0.0, 0.0);

  for is_cut in [false, true] {
    let mut scene: ProbedScene<'_> = ProbedScene::new(&context);

    scene.frame(Vec3::ZERO);

    assert_eq!(scene.count_drawn_from(Vec3::ZERO), 6, "every face on its first frame");

    if is_cut {
      scene.cube.restart(ViewRestart::Cut);
      scene.frame(there);

      assert_eq!(
        scene.count_drawn_from(there),
        6,
        "every face from where the camera cut to, that frame"
      );
      assert!(scene.cube.is_completing(), "the sky's refill blurs them that frame");
    } else {
      for _ in 0..6 {
        scene.frame(there);
      }

      assert!(scene.count_drawn_from(there) < 2, "a jump's faces wait their bands");
    }
  }
}

// A cube at rest lights a face every few frames. Once the lighting cut to another it lights all six on that frame, from
// the geometry it kept, though the camera strayed from where that was drawn; then each in its turn again.
#[test]
fn lights_every_face_again_the_frame_the_lighting_cut() {
  let Some(context) = create_test_context("to hold the reflection probe's faces") else {
    return;
  };
  let mut scene: ProbedScene<'_> = ProbedScene::new(&context);

  scene.frame(Vec3::ZERO);
  scene.frame(Vec3::ZERO);

  assert_eq!(scene.cube.count_lit(), 0, "at rest");

  scene.cube.restart(ViewRestart::Light);
  scene.frame(Vec3::new(40.0, 0.0, 0.0));

  assert_eq!(scene.cube.count_lit(), 6);
  assert_eq!(scene.count_drawn_from(Vec3::ZERO), 6, "none drawn again");

  scene.frame(Vec3::ZERO);

  assert_eq!(scene.cube.count_lit(), 0);
}
