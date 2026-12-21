use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderReflectionProbeResolution, RenderShadowSettings};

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

// A cube draws every face on its first frame. A camera that jumped redraws the faces band by band, each in its turn, on
// a frame with no time to spare; after a cut every face is drawn whole again from where it stands, all six that frame.
#[test]
fn draws_every_face_again_from_where_the_camera_cut_to() {
  let Some(context) = create_test_context("to hold the reflection probe's faces") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);
  let probe: RenderReflectionProbeResolution = RenderReflectionProbeResolution::R256;
  let there: Vec3 = Vec3::new(40.0, 0.0, 0.0);

  for is_cut in [false, true] {
    let mut cube: ReflectionProbeCube = ReflectionProbeCube::new(device, &ViewBinding::create_layout(device));
    let mut frame = |cube: &mut ReflectionProbeCube, position: Vec3| {
      let camera: CameraView = CameraView::new(
        position,
        glam::camera::rh::view::look_at_mat4(position, position + Vec3::Z, Vec3::Y),
        60.0,
        1.0,
        0.1,
        1000.0,
      );
      let shadow: ShadowFrame<'_> = ShadowFrame {
        scene: &statics,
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
      cube.offer(device, &shadow, probe, &mut scheduler);
      scheduler.grant();
      culls.begin(statics.cull.get_list_bytes());
      cube.commit(&mut encoder, &shadow, probe, (&scheduler, &mut culls));
    };
    let count_there = |cube: &ReflectionProbeCube| {
      cube
        .list_drawn_from()
        .iter()
        .filter(|position| **position == Some(there))
        .count()
    };

    frame(&mut cube, Vec3::ZERO);

    assert!(
      cube.list_drawn_from().iter().all(Option::is_some),
      "every face on its first frame"
    );

    if is_cut {
      cube.restart(ViewRestart::Cut);
      frame(&mut cube, there);

      assert_eq!(
        count_there(&cube),
        6,
        "every face from where the camera cut to, that frame"
      );
      assert!(cube.is_completing(), "the sky's refill blurs them that frame");
    } else {
      for _ in 0..6 {
        frame(&mut cube, there);
      }

      assert!(count_there(&cube) < 2, "a jump's faces wait their bands");
    }
  }
}
