use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{CameraFrame, CameraView};

use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;

fn create_view(position: Vec3, height: u32, bias: f32) -> TextureStreamingView {
  let camera: CameraView = CameraFrame {
    position,
    ..CameraFrame::default()
  }
  .to_view(1.0, f32::INFINITY);

  TextureStreamingView::new(&camera, height, bias)
}

/// Measures a surface whose coordinates span a metre each.
fn measure(view: &TextureStreamingView, sphere: Vec4) -> TextureFootprint {
  view.measure(&TextureStreamingBounds {
    sphere,
    uv_density: Vec2::ONE,
    surface: 0,
  })
}

#[test]
fn a_pixel_spans_more_the_farther_a_surface_is() {
  let view: TextureStreamingView = create_view(Vec3::ZERO, 1000, 0.0);
  let near: TextureFootprint = measure(&view, Vec4::new(30.0, 0.0, 0.0, 5.0));
  let far: TextureFootprint = measure(&view, Vec4::new(50.0, 0.0, 0.0, 5.0));

  // Twenty metres left once the eye came nearer by its margin, then forty.
  assert!((far.load.x / near.load.x - 2.0).abs() < 1e-3, "{near:?} {far:?}");
  assert!(
    near.keep.x < near.load.x,
    "a mip is kept from farther than it is loaded"
  );
}

#[test]
fn a_view_inside_a_surface_spans_the_least() {
  let view: TextureStreamingView = create_view(Vec3::ZERO, 1000, 0.0);
  let inside: TextureFootprint = measure(&view, Vec4::new(1.0, 0.0, 0.0, 20.0));

  assert!(inside.load.x > 0.0 && inside.load == inside.keep);
}

#[test]
fn a_mip_bias_and_a_taller_target_read_finer() {
  let sphere: Vec4 = Vec4::new(30.0, 0.0, 0.0, 0.0);
  let get_load = |height: u32, bias: f32| measure(&create_view(Vec3::ZERO, height, bias), sphere).load.x;
  let plain: f32 = get_load(1000, 0.0);

  assert!((get_load(1000, -1.0) * 2.0 - plain).abs() < 1e-6);
  assert!((get_load(2000, 0.0) * 2.0 - plain).abs() < 1e-6);
}

// A pixel in the corner of a square 90 degree frame is seen 54.7 degrees off the axis. On a surface facing the eye there
// it spans a third of what it spans in the middle at the same distance, across its shorter side.
#[test]
fn a_frames_corner_reads_finer_than_its_middle() {
  let camera: CameraView = CameraFrame {
    field_of_view: 90.0,
    ..CameraFrame::default()
  }
  .to_view(1.0, f32::INFINITY);
  let view: TextureStreamingView = TextureStreamingView::new(&camera, 1000, 0.0);
  let load: f32 = measure(&view, Vec4::new(30.0, 0.0, 0.0, 0.0)).load.x;
  let middle: f32 = 2.0 * 25.0 / 1000.0;

  assert!((load * 3.0 - middle).abs() < 1e-3, "{load}");
}

#[test]
fn a_view_is_measured_again_once_it_moves_a_metre_or_its_lens_changes() {
  let view: TextureStreamingView = create_view(Vec3::ZERO, 1000, 0.0);

  assert!(create_view(Vec3::new(0.9, 0.0, 0.0), 1000, 0.0).is_served_by(&view));
  assert!(!create_view(Vec3::new(1.1, 0.0, 0.0), 1000, 0.0).is_served_by(&view));
  assert!(!create_view(Vec3::ZERO, 1100, 0.0).is_served_by(&view));
}
