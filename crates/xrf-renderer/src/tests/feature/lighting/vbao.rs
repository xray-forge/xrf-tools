use xrf_math::glam::{Mat4, Vec4};
use xrf_renderer_contract::{
  RenderAmbientOcclusionMethod, RenderAmbientOcclusionSettings, RenderAmbientOcclusionVbaoSettings, RenderLighting,
  RenderViewOptions,
};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::lighting::bitmask::vbao::vbao_frame::VbaoFrame;
use crate::feature::lighting::bitmask::vbao::vbao_light::VbaoLight;
use crate::feature::lighting::bitmask::vbao::vbao_uniform::VbaoUniform;
use crate::feature::weather::sky::irradiance::sky_harmonics::SkyHarmonics;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

fn vbao(accumulation: u32) -> RenderAmbientOcclusionSettings {
  RenderAmbientOcclusionSettings {
    method: RenderAmbientOcclusionMethod::Vbao,
    vbao: RenderAmbientOcclusionVbaoSettings {
      accumulation,
      ..RenderAmbientOcclusionVbaoSettings::default()
    },
    ..RenderAmbientOcclusionSettings::default()
  }
}

fn lighting_with(options: &RenderViewOptions) -> LightingUniform {
  LightingUniform::new(
    &RenderLighting::default(),
    Mat4::IDENTITY,
    options,
    &LightingFrame {
      exposure: ExposureDecisions::default(),
      display: Vec4::ZERO,
      light_units: LightUnits::NONE,
      daylight: None,
      sky_blend: 0.0,
      is_irradiance_up: false,
      cloud_drift: Vec4::ZERO,
      sun_sprite: Vec4::ZERO,
      sky_harmonics: SkyHarmonics::default(),
    },
  )
}

// Accumulating, the noise turns with the frame and comes back to its start; gathering nothing, it holds still and
// nothing is carried.
#[test]
fn turns_its_noise_only_while_it_accumulates() {
  let uniform = |settings: &RenderAmbientOcclusionSettings, frame: u32| {
    VbaoUniform::new(
      settings,
      VbaoLight::default(),
      VbaoFrame {
        projection: Mat4::IDENTITY,
        size: (800, 600),
        frame,
        has_history: true,
        has_light_history: false,
      },
    )
  };
  let gathering: RenderAmbientOcclusionSettings = vbao(8);
  let still: RenderAmbientOcclusionSettings = vbao(1);

  assert_ne!(uniform(&gathering, 0).slice_noise, uniform(&gathering, 1).slice_noise);
  assert_ne!(uniform(&gathering, 0).step_noise, uniform(&gathering, 1).step_noise);
  assert_eq!(uniform(&gathering, 3).slice_noise, uniform(&gathering, 259).slice_noise);
  assert_eq!(uniform(&gathering, 0).has_history, 1.0);
  assert_eq!(uniform(&gathering, 0).frames, 8.0);
  assert_eq!(uniform(&still, 0).slice_noise, uniform(&still, 5).slice_noise);
  assert_eq!(uniform(&still, 5).has_history, 0.0);
  assert_eq!(uniform(&still, 0).reach, 120.0);
  assert_eq!(uniform(&still, 0).spread, 2.0 / 800.0);
}

// The occlusion darkens only where it is searched, and only VBAO bounces light back into it.
#[test]
fn bounces_light_only_where_the_vbao_is_drawn() {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.features.ambient_occlusion = vbao(8);

  let drawn: LightingUniform = lighting_with(&options);

  assert_eq!(drawn.params.w, 1.0);
  assert_eq!(drawn.params.x, 1.0);

  options.mode.is_wireframe = true;

  let wireframe: LightingUniform = lighting_with(&options);

  assert_eq!(wireframe.params.w, 0.0);
  assert_eq!(wireframe.params.x, 0.0);

  options.mode.is_wireframe = false;
  options.features.ambient_occlusion.method = RenderAmbientOcclusionMethod::Gtao;

  let gtao: LightingUniform = lighting_with(&options);

  assert_eq!(gtao.params.w, 1.0);
  assert_eq!(gtao.params.x, 0.0);
}
