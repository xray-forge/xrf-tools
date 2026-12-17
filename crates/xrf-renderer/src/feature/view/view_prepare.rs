use std::sync::Arc;

use xrf_dlss::Dlss;
use xrf_renderer_contract::{CameraView, RenderLevelWeather, RenderLighting, RenderRect, RenderViewOptions};

use crate::pass::level_passes::LevelPasses;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::scene::texture::weather_textures::WeatherTextures;

/// What a view readies its frame from: the GPU and its passes, the camera, the sizes the frame is drawn, resolved and
/// shown at, the options, and the weather's light, textures and clock rate.
pub(crate) struct ViewPrepare<'a> {
  pub device: &'a wgpu::Device,
  pub queue: &'a wgpu::Queue,
  pub dlss: Option<&'a Dlss>,
  pub passes: LevelPasses<'a>,
  pub view: &'a CameraView,
  /// The lens it draws first-person places through; none where it draws none.
  pub first_person: Option<FirstPersonLens>,
  /// Texels the frame is drawn at.
  pub drawn: (u32, u32),
  /// Texels the frame is resolved at, past any upscaler.
  pub resolved: (u32, u32),
  /// Where the viewport shows it.
  pub output: RenderRect,
  pub options: &'a RenderViewOptions,
  pub lighting: &'a RenderLighting,
  pub weather: Option<&'a Arc<RenderLevelWeather>>,
  pub weather_textures: WeatherTextures<'a>,
  /// How fast the weather's clock runs against real time.
  pub weather_rate: f32,
}
