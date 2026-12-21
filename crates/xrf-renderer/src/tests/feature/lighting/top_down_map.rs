use xrf_math::glam;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderShadowSettings};

use crate::feature::lighting::shadows::shadow_frame::ShadowFrame;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::lighting::shadows::top_down::top_down_map::TopDownMap;
use crate::feature::lighting::shadows::top_down::top_down_shape::TopDownShape;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_time::at;

#[test]
fn draws_the_columns_a_map_moved_into() {
  assert_eq!(TopDownMap::get_strips((64, 0), 2048), [Some([1984, 0, 64, 2048]), None]);
  assert_eq!(TopDownMap::get_strips((-64, 0), 2048), [Some([0, 0, 64, 2048]), None]);
}

#[test]
fn draws_the_rows_a_map_moved_into() {
  assert_eq!(
    TopDownMap::get_strips((0, 128), 2048),
    [None, Some([0, 1920, 2048, 128])]
  );
  assert_eq!(TopDownMap::get_strips((0, -64), 2048), [None, Some([0, 0, 2048, 64])]);
}

#[test]
fn draws_the_rows_beside_the_columns_once() {
  // Moved both ways, the rows leave out the columns already drawn, so no texel is drawn twice.
  assert_eq!(
    TopDownMap::get_strips((-64, 128), 2048),
    [Some([0, 0, 64, 2048]), Some([64, 1920, 1984, 128])]
  );
  assert_eq!(
    TopDownMap::get_strips((64, -64), 2048),
    [Some([1984, 0, 64, 2048]), Some([0, 0, 1984, 64])]
  );
}

#[test]
fn draws_nothing_where_a_map_did_not_move() {
  assert_eq!(TopDownMap::get_strips((0, 0), 2048), [None, None]);
}

// A drawn map the camera moved off waits its turn on a frame with no time to spare, its window still the old place's;
// after a cut it is drawn whole that frame, about where the camera stands.
#[test]
fn draws_a_map_whole_at_once_after_a_cut() {
  let Some(context) = create_test_context("to hold a top-down map") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let statics: StaticScene = StaticScene::new(device, queue);
  let settings: RenderShadowSettings = RenderShadowSettings::default();
  let mut culls: ShadowCulls = ShadowCulls::new(device);

  for shape in [
    TopDownShape::RAIN_SHADOW_MAP,
    TopDownShape::LEVEL_SURFACE,
    TopDownShape::LEVEL_WATER,
  ] {
    let mut map: TopDownMap = TopDownMap::new(device, &ViewBinding::create_layout(device), shape);
    let mut frame = |map: &mut TopDownMap, x: f32, is_cut: bool| -> bool {
      let camera: CameraView = CameraView::new(
        Vec3::new(x, 0.0, 0.0),
        glam::camera::rh::view::look_at_mat4(Vec3::new(x, 0.0, 0.0), Vec3::new(x, 0.0, 1.0), Vec3::Y),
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

      if is_cut {
        map.cut();
      }

      scheduler.begin(0.0, &[], &[]);
      map.offer(&shadow, &mut scheduler);
      scheduler.grant();
      culls.begin(statics.cull.get_list_bytes());
      map.commit(&mut encoder, &shadow, (&scheduler, &mut culls));

      map.is_due()
    };
    let far: f32 = shape.width * 3.0;

    assert!(frame(&mut map, 0.0, false), "a map never drawn is drawn at once");
    assert!(!frame(&mut map, far, false), "a moved map waits its turn");
    assert!(
      map.get_window().x.abs() < shape.width,
      "its window still the old place's"
    );
    assert!(frame(&mut map, far, true), "after a cut it is drawn that frame");
    assert!(
      (map.get_window().x - far).abs() <= shape.step,
      "about where the camera stands"
    );
  }
}
