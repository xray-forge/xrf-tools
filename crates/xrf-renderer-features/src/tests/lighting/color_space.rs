use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RenderColorSpace, RenderDisplayTransform, RenderExposureSettings, RenderLightFalloff, RenderLightLevel,
  RenderLightScales, RenderLighting, RenderRect, RenderTonemapMode, RenderViewOptions, get_light_specular, luminance,
};
use xrf_renderer_scene::{
  LightUnits, PHYSICAL_LIGHT_UNIT, anchored_light, authored_colour, authored_light, srgb_decoded, srgb_encoded,
};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::exposure::exposure_step::ExposureStep;
use crate::feature::image::exposure::exposure_uniform::ExposureUniform;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::image::present::display::display_mode::DisplayMode;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::tests::shader::gpu_probe::run_gpu_probe;

fn linear() -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.features.color_space = RenderColorSpace::Linear;

  options
}

fn lighting_with(options: &RenderViewOptions, lighting: &RenderLighting) -> LightingUniform {
  lighting_at(options, lighting, PreExposure::NONE)
}

fn lighting_at(options: &RenderViewOptions, lighting: &RenderLighting, pre_exposure: PreExposure) -> LightingUniform {
  LightingUniform::new(
    lighting,
    Mat4::IDENTITY,
    options,
    &LightingFrame {
      exposure: ExposureDecisions {
        pre_exposure,
        ..ExposureDecisions::default()
      },
      display: Vec4::ZERO,
      light_units: LightUnits::of(options, lighting),
      daylight: None,
      sky_blend: 0.0,
      is_irradiance_up: false,
      cloud_drift: Vec4::ZERO,
      sun_sprite: Vec4::ZERO,
    },
  )
}

// Zero is gamma lighting, one linear light with the parabolic falloff, and two with the windowed inverse square.
#[test]
fn the_camera_tells_the_shaders_the_lights_level() {
  let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.5, 100.0);
  let output = |options: &RenderViewOptions| {
    CameraUniform::new(&view, RenderRect::default(), Vec4::ZERO)
      .with_physical_light(options)
      .output
      .w
  };
  let at = |level: RenderLightLevel, falloff: RenderLightFalloff| {
    let mut options: RenderViewOptions = lit(linear());

    options.features.light_level = level;
    options.features.lights.falloff = falloff;

    output(&options)
  };

  assert_eq!(output(&lit(RenderViewOptions::default())), 0.0);
  assert_eq!(at(RenderLightLevel::Authored, RenderLightFalloff::InverseSquare), 1.0);
  assert_eq!(at(RenderLightLevel::Anchored, RenderLightFalloff::InverseSquare), 2.0);
  assert_eq!(at(RenderLightLevel::Anchored, RenderLightFalloff::Parabolic), 1.0);
  assert_eq!(at(RenderLightLevel::Physical, RenderLightFalloff::Parabolic), 2.0);
}

fn lit(mut options: RenderViewOptions) -> RenderViewOptions {
  options.mode.is_lit = true;
  options.mode.is_wireframe = false;

  options
}

#[test]
fn only_the_authored_levels_sum_their_diffuse_light() {
  let lighting: RenderLighting = RenderLighting::default();
  let authored: LightingUniform = lighting_with(&linear(), &lighting);
  let mut levels: RenderViewOptions = linear();

  levels.features.light_level = RenderLightLevel::Physical;

  let gain: f32 = LightUnits::of(&linear(), &lighting).light_gain;

  assert!((authored.summed_light.x - gain).abs() < 1e-6);
  assert_eq!(
    lighting_with(&RenderViewOptions::default(), &lighting).summed_light.x,
    0.0
  );
  assert_eq!(lighting_with(&levels, &lighting).summed_light.x, 0.0);
  assert_eq!(authored.pictures.x, 1.0);
}

#[test]
fn the_levels_whose_light_adds_shade_by_the_shared_brdf() {
  let levels: Vec<RenderViewOptions> = [
    RenderLightLevel::Authored,
    RenderLightLevel::Anchored,
    RenderLightLevel::Physical,
  ]
  .map(|light_level| {
    let mut options: RenderViewOptions = linear();

    options.features.light_level = light_level;

    options
  })
  .into_iter()
  .chain([RenderViewOptions::default()])
  .collect();
  let uniforms: Vec<LightingUniform> = levels
    .iter()
    .map(|options| lighting_with(options, &RenderLighting::default()))
    .collect();
  let shared: Vec<bool> = uniforms.iter().map(LightingUniform::is_brdf_shared).collect();

  assert_eq!(shared, [false, true, true, false]);

  let cases: Vec<(Vec4, Vec4)> = uniforms.iter().map(|it| (it.shading, it.summed_light)).collect();
  let Some(answers) = run_gpu_probe(
    "common/lighting",
    "var state: Lighting;
  state.shading = first;
  state.summed_light = second;
  answer = vec3<f32>(f32(is_brdf_shared(state)));",
    &cases,
  ) else {
    return;
  };
  let shaded: Vec<bool> = answers.iter().map(|it| it.x > 0.5).collect();

  assert_eq!(shaded, shared, "the shaders");
}

#[test]
fn only_the_physical_levels_weigh_the_specular_by_the_light() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::splat(0.1),
    ..RenderLighting::default()
  };
  let gamma: RenderViewOptions = RenderViewOptions::default();
  let authored: RenderViewOptions = linear();
  let mut levels: RenderViewOptions = linear();

  levels.features.light_level = RenderLightLevel::Physical;

  assert!(!gamma.is_specular_linear());
  assert!(!authored.is_specular_linear());
  assert!(levels.is_specular_linear());

  let weight: f32 = lighting_with(&gamma, &lighting).sun.w;
  let units: LightUnits = LightUnits::of(&authored, &lighting);
  let summed: f32 = lighting_with(&authored, &lighting).sun.w / (units.weather * units.light_gain);

  assert!(
    (summed / weight - 1.0).abs() < 1e-5,
    "{summed} against gamma lighting's {weight}"
  );
  assert!(
    weight
      > get_light_specular(
        authored_light(lighting.get_sun_color(&gamma.features.light_scales), true),
        true
      )
  );
}

// The extended Reinhard curve is near linear in the dark, where AgX's toe darkens, and bends a bright key down more
// than PBR Neutral, which is linear below its shoulder.
#[test]
fn only_agx_and_pbr_neutral_are_anchored() {
  let daylit: f32 = ExposureHistogramUniform::get_daylit_key(ExposureHistogramUniform::get_daylight_scale(0.0));

  for mode in [
    DisplayMode::AsIs,
    DisplayMode::Tonemapped,
    DisplayMode::ExtendedReinhard,
  ] {
    assert_eq!(mode.get_anchor_stops(daylit, 1.0), 0.0, "{mode:?}");
  }

  for mode in [DisplayMode::Agx, DisplayMode::PbrNeutral] {
    assert!(
      mode.get_anchor_stops(daylit / 64.0, 1.0) > mode.get_anchor_stops(daylit, 1.0),
      "{mode:?}"
    );
  }
}

#[test]
fn srgb_decoding_inverts_the_encoding_and_continues_past_white() {
  for linear in [0.0, 0.002, 0.0031308, 0.05, 0.18, 0.5, 1.0] {
    assert!((srgb_decoded(srgb_encoded(linear)) - linear).abs() < 1e-5, "{linear}");
  }

  // A lumscale of two makes the sun brighter than white.
  assert!(srgb_decoded(2.0) > 4.0);
}

#[test]
fn a_painted_opacity_blends_in_linear_light_as_it_does_in_display_values() {
  let mut cases: Vec<(Vec4, Vec4)> = Vec::new();

  for behind in [0.0, 0.2, 0.5, 0.9, 0.999, 1.0, 2.0] {
    for opacity in [0.0, 0.06, 0.35, 1.0] {
      cases.push((Vec4::new(opacity, behind, 0.0, 0.0), Vec4::ZERO));
    }
  }

  let Some(answers) = run_gpu_probe(
    "common/srgb",
    "answer = vec3<f32>(linear_opacity(first.x, first.y));",
    &cases,
  ) else {
    return;
  };

  // Over a background shown at `behind` of the colour's brightness.
  for ((case, _), answer) in cases.iter().zip(answers) {
    let (opacity, behind): (f32, f32) = (case.x, case.y);
    let blended: f32 = (behind.powf(2.2) * (1.0 - answer.x) + answer.x).powf(1.0 / 2.2);

    assert!(
      (blended - (behind + (1.0 - behind) * opacity)).abs() < 2e-3,
      "{opacity} over {behind}: {}",
      answer.x
    );
  }
}

#[test]
fn authored_colours_are_decoded_only_under_the_physical_light() {
  let colour: Vec3 = Vec3::new(1.0, 0.5, 0.25);

  assert_eq!(authored_colour(colour, false), colour);
  assert!((authored_colour(colour, true) - Vec3::new(1.0, srgb_decoded(0.5), srgb_decoded(0.25))).length() < 1e-6);
}

#[test]
fn authored_lights_keep_their_strength_and_decode_their_hue() {
  let warm: Vec3 = Vec3::new(2.2, 1.76, 1.43);
  let lit: Vec3 = authored_light(warm, true);

  assert_eq!(authored_light(warm, false), warm);
  assert!((authored_light(Vec3::splat(0.04), true) - Vec3::splat(0.04)).length() < 1e-6);
  assert!((luminance(lit) - luminance(warm)).abs() < 1e-5);
  assert!((lit.y / lit.x - srgb_decoded(0.8)).abs() < 1e-5);
  assert_eq!(authored_light(Vec3::ZERO, true), Vec3::ZERO);
}

// The fog, the sky's tint and the forward passes' values stay display values, which each pass converts itself.
#[test]
fn the_lighting_decodes_what_it_lights_with_and_flags_the_shaders() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::new(1.0, 0.5, 0.25),
    sky_light_color: Vec3::splat(2.0),
    ..RenderLighting::default()
  };
  let gamma: LightingUniform = lighting_with(&RenderViewOptions::default(), &lighting);
  let physical: LightingUniform = lighting_with(&linear(), &lighting);

  assert_eq!(gamma.shading.w, 0.0);
  assert_eq!(physical.shading.w, 1.0);
  let gain: f32 = LightUnits::get_key_gain(gamma.sun.truncate());
  let sun: Vec3 = physical.sun.truncate() / PHYSICAL_LIGHT_UNIT;

  assert!((sun - authored_light(gamma.sun.truncate(), true) * gain).length() < 1e-5);
  assert!((luminance(sun) - luminance(authored_colour(gamma.sun.truncate(), true))).abs() < 1e-5);
  assert_eq!(gamma.pre_exposure.z, 1.0);
  assert_eq!(physical.pre_exposure.z, PHYSICAL_LIGHT_UNIT);
  assert_eq!(physical.fog_color, gamma.fog_color);
  assert_eq!(physical.sky, gamma.sky);
  assert_eq!(physical.forward_sun, gamma.forward_sun);
  assert_eq!(physical.forward_sky_light, gamma.forward_sky_light);
}

#[test]
fn the_lighting_arrives_at_the_pre_exposure() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::new(1.0, 0.5, 0.25),
    ambient_color: Vec3::splat(0.2),
    ..RenderLighting::default()
  };
  let pre_exposure: PreExposure = PreExposure {
    current: 4.0,
    previous: 2.0,
  };
  let plain: LightingUniform = lighting_with(&linear(), &lighting);
  let scaled: LightingUniform = lighting_at(&linear(), &lighting, pre_exposure);
  let unit: f32 = LightUnits::of(&linear(), &lighting).weather;

  assert!((scaled.sun - plain.sun * 4.0).length() < 1e-5);
  assert!((scaled.ambient - plain.ambient * 4.0).length() < 1e-5);
  assert_eq!(scaled.pre_exposure, Vec4::new(4.0, 2.0, unit, unit));
  assert_eq!(plain.pre_exposure, Vec4::new(1.0, 1.0, unit, unit));
  assert_eq!(scaled.fog_color, plain.fog_color);
  assert_eq!(scaled.sky, plain.sky);
  assert_eq!(scaled.forward_sun, plain.forward_sun);
}

#[test]
fn each_view_is_shown_by_its_color_spaces_display_mode() {
  let mut tonemapped: RenderViewOptions = RenderViewOptions::default();

  tonemapped.features.tonemap = RenderTonemapMode::Output;
  assert_eq!(DisplayMode::of(&RenderViewOptions::default()), DisplayMode::AsIs);
  assert_eq!(DisplayMode::of(&tonemapped), DisplayMode::Tonemapped);
  assert_eq!(DisplayMode::of(&linear()), DisplayMode::ExtendedReinhard);

  for (transform, mode) in [
    (RenderDisplayTransform::ExtendedReinhard, DisplayMode::ExtendedReinhard),
    (RenderDisplayTransform::Agx, DisplayMode::Agx),
    (RenderDisplayTransform::PbrNeutral, DisplayMode::PbrNeutral),
  ] {
    let mut options: RenderViewOptions = linear();

    options.features.display_transform = transform;
    assert_eq!(DisplayMode::of(&options), mode);
  }

  let mut unlit: RenderViewOptions = linear();

  unlit.mode.is_lit = false;
  assert_eq!(DisplayMode::of(&unlit), DisplayMode::AsIs);
}

#[test]
fn the_physical_light_is_in_cd_per_square_metre() {
  let lighting: RenderLighting = RenderLighting::default();
  let sun: Vec3 = lighting.get_sun_color(&RenderLightScales::default());

  assert_eq!(
    LightUnits::of(&RenderViewOptions::default(), &lighting),
    LightUnits::NONE
  );
  assert_eq!(
    LightUnits::of(&linear(), &lighting),
    LightUnits {
      weather: PHYSICAL_LIGHT_UNIT,
      local: PHYSICAL_LIGHT_UNIT,
      light_gain: LightUnits::get_key_gain(sun),
    }
  );

  let mut levels: RenderViewOptions = linear();

  levels.features.light_level = RenderLightLevel::Physical;
  assert_eq!(
    LightUnits::of(&levels, &lighting),
    LightUnits {
      weather: PHYSICAL_LIGHT_UNIT,
      local: PHYSICAL_LIGHT_UNIT * LightUnits::PHYSICAL_LOCAL,
      light_gain: 1.0,
    }
  );

  let daylight: f32 = ExposureHistogramUniform::get_daylight_scale(0.0);
  let shown: f32 = ExposureHistogramUniform::MIDDLE_GREY * ExposureHistogramUniform::DAYLIT_STOPS.exp2();

  assert!((daylight * ExposureHistogramUniform::DAYLIT_LOG.exp2() - shown).abs() < 1e-5);
  assert!((ExposureHistogramUniform::get_daylight_scale(1.0) / daylight - 2.0).abs() < 1e-4);

  let land: f32 = ExposureHistogramUniform::DAYLIT_LOG;
  let law = |land: f32| ExposureHistogramUniform::get_law_scale(0.0, land);

  assert!((law(land) / daylight - 1.0).abs() < 1e-4);
  assert!((law(land - 1.0) / law(land) - (1.0 - ExposureHistogramUniform::KEPT_SHARE).exp2()).abs() < 1e-4);
}

#[test]
fn the_authored_levels_expose_as_the_average_meter_does() {
  let settings: RenderExposureSettings = RenderExposureSettings {
    middle_gray: 1.5,
    low_luminance: 0.5,
    amount: 1.0,
    compensation: 0.5,
    ..RenderExposureSettings::default()
  };
  let step: ExposureStep = ExposureStep {
    delta: 0.016,
    average_blend: 0.3,
    is_snapped: false,
    is_held: false,
  };
  let authored = ExposureHistogramUniform::new(&settings, RenderLightLevel::Authored, step);
  let physical = ExposureHistogramUniform::new(&settings, RenderLightLevel::Physical, step);
  let average: ExposureUniform = ExposureUniform::new(&settings, 0.3);

  assert_eq!(authored.is_average_metered, 1.0);
  assert_eq!(physical.is_average_metered, 0.0);
  assert_eq!(
    (
      authored.average_target,
      authored.average_weight,
      authored.average_floor,
      authored.average_blend
    ),
    (
      average.target_gray,
      average.weight,
      average.floor_luminance,
      average.blend
    )
  );
  assert!((authored.compensation_scale - 0.5_f32.exp2()).abs() < 1e-6);

  let held: f32 = ExposureHistogramUniform::get_held_scale(RenderLightLevel::Authored, 0.5);

  assert!((held * PHYSICAL_LIGHT_UNIT / 0.5_f32.exp2() - 1.0).abs() < 1e-5);
  assert_eq!(
    ExposureHistogramUniform::get_held_scale(RenderLightLevel::Physical, 0.5),
    ExposureHistogramUniform::get_daylight_scale(0.5)
  );

  // The inverse is `average_scale` in `frame/exposure_histogram`.
  for scale in [1.0 / 128.0, 0.6, 1.5, 20.0] {
    let authored: f32 = ExposureHistogramUniform::get_authored_scale(scale, 0.5);
    let average: f32 = (PHYSICAL_LIGHT_UNIT * authored / 0.5_f32.exp2()).powf(1.0 / 2.2);

    assert!((average / scale - 1.0).abs() < 1e-4, "{average} against {scale}");
  }
}

#[test]
fn the_anchored_levels_add_the_lights_the_display_shows_at_their_anchors() {
  let (sun, sky_light, ambient): (Vec3, Vec3, Vec3) = (Vec3::new(1.0, 0.93, 0.85), Vec3::splat(0.4), Vec3::splat(0.07));
  let decoded = |light: Vec3| light.powf(2.2);
  let fill: Vec3 = anchored_light(ambient, Vec3::ZERO);
  let sky: Vec3 = anchored_light(sky_light, ambient);
  let sunlit: Vec3 = anchored_light(sun, sky_light + ambient);

  assert!((fill + sky - decoded(sky_light + ambient)).length() < 1e-5);
  assert!((fill + sky + sunlit - decoded(sun + sky_light + ambient)).length() < 1e-5);
  assert!(fill.x + sky.x * 0.5 > decoded(sky_light * 0.5 + ambient).x * 1.5);
  assert_eq!(anchored_light(Vec3::ZERO, ambient), Vec3::ZERO);
}

// Combine, the sun and the lamps take the strength of the puddles' reflections from this slot.
#[test]
fn a_puddle_reflects_as_water_does_at_the_default_reflectivity() {
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let strength = |options: &RenderViewOptions| lighting_with(options, &RenderLighting::default()).reflection_cut.w;

  assert_eq!(strength(&options), 1.0);

  for (reflectivity, expected) in [(0.0, 0.0), (1.0, 2.5)] {
    options.features.rain.reflectivity = reflectivity;

    assert_eq!(strength(&options), expected);
  }
}
