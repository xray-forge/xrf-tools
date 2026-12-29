use std::sync::Arc;

use xrf_dlss::Dlss;
use xrf_renderer_contract::{CameraView, RenderLevelWeather, RenderLighting, RenderRect, RenderViewOptions};

use crate::feature::view::level_passes::LevelPasses;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::scene::texture::weather_textures::WeatherTextures;

/// Inputs a view prepares its frame from: the GPU and its passes, the camera, the frame sizes, the options, and the
/// weather's light, textures and clock rate.
pub(crate) struct ViewPrepare<'a> {
  pub device: &'a wgpu::Device,
  pub queue: &'a wgpu::Queue,
  pub dlss: Option<&'a Dlss>,
  pub passes: LevelPasses<'a>,
  pub view: &'a CameraView,
  /// Lens of first-person places, or `None` when the view draws none.
  pub first_person: Option<FirstPersonLens>,
  /// Size the frame is drawn at, in texels.
  pub drawn: (u32, u32),
  /// Size the frame is resolved at, after any upscaler, in texels.
  pub resolved: (u32, u32),
  /// Rectangle the viewport shows the frame in.
  pub output: RenderRect,
  pub options: &'a RenderViewOptions,
  pub lighting: &'a RenderLighting,
  pub weather: Option<&'a Arc<RenderLevelWeather>>,
  pub weather_textures: WeatherTextures<'a>,
  /// Rate of the weather's clock relative to real time.
  pub weather_rate: f32,
}
