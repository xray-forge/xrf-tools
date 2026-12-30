use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::CameraFrame;

use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;
use crate::scene::texture::streaming::texture_streaming_scene::TextureStreamingScene;
use crate::scene::texture::streaming::texture_streaming_surface::TextureStreamingSurface;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;

const BASE: u32 = 3;
const DETAIL: u32 = 7;

fn create_surface() -> TextureStreamingSurface {
  let mut surface: StaticSurface = StaticSurface {
    tiling: 1.0,
    detail_scale: 4.0,
    ..bytemuck::Zeroable::zeroed()
  };

  surface.textures[StaticSurface::BASE] = BASE;
  surface.textures[StaticSurface::DETAIL] = DETAIL;

  TextureStreamingSurface::of(&surface)
}

fn create_bounds(distance: f32, surface: u32) -> TextureStreamingBounds {
  TextureStreamingBounds {
    sphere: Vec4::new(distance, 0.0, 0.0, 1.0),
    uv_density: Vec2::new(0.5, 0.25),
    surface,
  }
}

fn measure(bounds: Vec<TextureStreamingBounds>) -> HashMap<u32, TextureFootprint> {
  let mut footprints: HashMap<u32, TextureFootprint> = HashMap::new();

  TextureStreamingScene {
    sectors: vec![bounds.into()],
    surfaces: Arc::new(vec![create_surface()]),
    views: vec![TextureStreamingView::new(
      &CameraFrame {
        position: Vec3::ZERO,
        ..CameraFrame::default()
      }
      .to_view(1.0, f32::INFINITY),
      1000,
      0.0,
    )],
  }
  .measure(&mut footprints);

  footprints
}

#[test]
fn a_texture_has_the_footprint_of_its_nearest_surface() {
  let near: HashMap<u32, TextureFootprint> = measure(vec![create_bounds(20.0, 0)]);

  assert_eq!(measure(vec![create_bounds(90.0, 0), create_bounds(20.0, 0)]), near);
  assert_ne!(measure(vec![create_bounds(90.0, 0)]), near);
}

#[test]
fn a_detail_repeats_more_often_than_its_base() {
  let measured: HashMap<u32, TextureFootprint> = measure(vec![create_bounds(20.0, 0)]);

  assert_eq!(measured.len(), 2);
  assert_eq!(measured[&DETAIL].load, measured[&BASE].load * 4.0);
}

// A sector's bounds may name a surface the scene has not stored yet.
#[test]
fn bounds_of_an_unknown_surface_are_ignored() {
  assert_eq!(measure(vec![create_bounds(20.0, 9)])[&BASE], TextureFootprint::NONE);
}
