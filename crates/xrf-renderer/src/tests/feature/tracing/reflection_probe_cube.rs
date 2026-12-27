use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution, RenderShadowSettings};

use crate::context::gpu_context::GpuContext;
use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::tracing::reflection_probe::reflection_probe_band::ReflectionProbeBand;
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

  fn frame(&mut self, position: Vec3) {
    self.frame_within(position, 0.0);
  }

  fn frame_within(&mut self, position: Vec3, budget: f32) {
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

    scheduler.begin(budget, &[], &[]);
    cube.offer(device, &shadow, PROBE, &mut scheduler);
    scheduler.grant();
    culls.begin(statics.cull.get_list_bytes());
    cube.commit(&mut encoder, &shadow, PROBE, (&scheduler, culls));
  }

  fn count_drawn_from(&self, position: Vec3) -> usize {
    let drawn: [Option<Vec3>; 6] = self.cube.list_drawn_from();

    drawn.iter().filter(|it| **it == Some(position)).count()
  }
}

// A cube draws every face on its first frame. After a jump the faces are redrawn band by band, even with no time to
// spare; after a cut all six are drawn that frame.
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

// A cube at rest relights a face in even bands, one every frame, and each face again after the same number of frames.
#[test]
fn relights_the_faces_of_a_cube_at_rest_in_turn_a_band_every_frame() {
  let Some(context) = create_test_context("to hold the reflection probe's faces") else {
    return;
  };
  let mut scene: ProbedScene<'_> = ProbedScene::new(&context);

  scene.frame(Vec3::ZERO);

  let waited: usize = (0..100)
    .take_while(|_| {
      scene.frame(Vec3::ZERO);

      scene.cube.count_lit() == 0
    })
    .count();
  let mut parts: [u32; 6] = [0; 6];

  assert_eq!(waited, 29, "each face keeps its light for thirty frames");

  // The band the wait ended on, then the rest of a turn of all six faces.
  for frame in 0..30 {
    if frame > 0 {
      scene.frame(Vec3::ZERO);
    }

    assert_eq!(scene.cube.count_lit(), 1, "frame {frame} lights one band");

    let lit: [Option<ReflectionProbeBand>; 6] = scene.cube.list_lit();
    let face: usize = lit.iter().position(Option::is_some).expect("a lit face");
    let band: ReflectionProbeBand = lit[face].expect("its band");

    assert!((3..=4).contains(&band.parts), "frame {frame} lights {band:?}");
    assert_eq!(band.first, parts[face], "bands follow each other");

    parts[face] += band.parts;
  }

  assert_eq!(parts, [ReflectionProbeBand::PARTS; 6]);
}

#[test]
fn limits_a_band_only_where_the_device_cannot_time_it() {
  let passes: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY;
  let encoders: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;

  assert_eq!(
    ReflectionProbeCube::get_band_parts_most(passes | encoders),
    ReflectionProbeBand::PARTS
  );
  assert_eq!(ReflectionProbeCube::get_band_parts_most(passes), 2);
  assert_eq!(ReflectionProbeCube::get_band_parts_most(wgpu::Features::empty()), 2);
}

// Under a budget that fits a whole face, the bands take as many frames as the device's limit asks, and the face shows
// on the next.
#[test]
fn draws_a_face_over_as_many_frames_as_its_bands_need() {
  let Some(context) = create_test_context("to hold the reflection probe's faces") else {
    return;
  };
  let there: Vec3 = Vec3::new(2.0, 0.0, 0.0);
  let bands: u32 = ReflectionProbeBand::PARTS / ReflectionProbeCube::get_band_parts_most(context.device.features());
  let mut scene: ProbedScene<'_> = ProbedScene::new(&context);

  scene.frame(Vec3::ZERO);

  for band in 0..bands {
    scene.frame_within(there, 1000.0);

    assert_eq!(scene.count_drawn_from(there), 0, "band {band} of {bands}");
  }

  scene.frame_within(there, 1000.0);

  assert_eq!(scene.count_drawn_from(there), 1);
}

// A cube at rest lights nothing until its faces are due. After a lighting cut it lights all six on that frame from its
// kept geometry, though the camera moved since, then none again.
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
