use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RenderColorSpace, RenderDisplayTransform, RenderExposureSettings, RenderLightFalloff, RenderLightLevel,
  RenderLightScales, RenderLighting, RenderRect, RenderTonemapMode, RenderViewOptions, get_light_specular, luminance,
};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::exposure::exposure_step::ExposureStep;
use crate::feature::image::exposure::exposure_uniform::ExposureUniform;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::image::present::display::display_mode::DisplayMode;
use crate::lighting::srgb::{anchored_light, authored_colour, authored_light, srgb_decoded, srgb_encoded};
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::view::camera_uniform::CameraUniform;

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

// The camera tells the shaders the light's level: nought under the engine's light, one where the lamps fall off by the
// engine's falloff, two by the windowed inverse square (`is_falloff_inverse_square`): the physical levels always, the
// anchored as their falloff setting asks, the authored never.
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
  assert_eq!(at(RenderLightLevel::Authored, RenderLightFalloff::Physical), 1.0);
  assert_eq!(at(RenderLightLevel::Anchored, RenderLightFalloff::Physical), 2.0);
  assert_eq!(at(RenderLightLevel::Anchored, RenderLightFalloff::Engine), 1.0);
  assert_eq!(at(RenderLightLevel::Physical, RenderLightFalloff::Engine), 2.0);
}

/// The options drawn lit and solid, as a level's view draws them.
fn lit(mut options: RenderViewOptions) -> RenderViewOptions {
  options.mode.is_lit = true;
  options.mode.is_wireframe = false;

  options
}

// The authored levels sum their diffuse light at the lights' gain and, unmetered, show the sky and the fog's colour alike;
// the engine's light and the physical levels sum nothing.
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

// The lights' specular weight follows their light only at the physical levels; under the engine's light and at the
// authored levels it is the engine's over the authored colour, at the authored levels at the lights' gain and unit, so
// `summed_specular` takes the engine's weight back as it joins the diffuse in display values.
#[test]
fn only_the_physical_levels_weigh_the_specular_by_the_light() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::splat(0.1),
    ..RenderLighting::default()
  };
  let engine: RenderViewOptions = RenderViewOptions::default();
  let authored: RenderViewOptions = linear();
  let mut levels: RenderViewOptions = linear();

  levels.features.light_level = RenderLightLevel::Physical;

  assert!(!engine.is_specular_linear());
  assert!(!authored.is_specular_linear());
  assert!(levels.is_specular_linear());

  let weight: f32 = lighting_with(&engine, &lighting).sun.w;
  let units: LightUnits = LightUnits::of(&authored, &lighting);
  let summed: f32 = lighting_with(&authored, &lighting).sun.w / (units.weather * units.light_gain);

  assert!(
    (summed / weight - 1.0).abs() < 1e-5,
    "{summed} against the engine's {weight}"
  );
  assert!(
    weight
      > get_light_specular(
        authored_light(lighting.get_sun_color(&engine.features.light_scales), true),
        true
      )
  );
}

// The engine's curve and the engine's own showing take no anchor; AgX and PBR Neutral each lift a darker frame's key
// further, the engine's curve near linear in the dark, where AgX's toe darkens, and bending a brighter key down more
// than PBR Neutral's linear run under its shoulder.
#[test]
fn only_agx_and_pbr_neutral_are_anchored() {
  let daylit: f32 = ExposureHistogramUniform::get_daylit_key(ExposureHistogramUniform::get_daylight_scale(0.0));

  for mode in [DisplayMode::AsIs, DisplayMode::Tonemapped, DisplayMode::EngineEncoded] {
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

  // An engine light brighter than white, as a lumscale of two makes the sun, decodes past one along the same curve.
  assert!(srgb_decoded(2.0) > 4.0);
}

#[test]
fn authored_colours_are_decoded_only_under_the_physical_light() {
  let colour: Vec3 = Vec3::new(1.0, 0.5, 0.25);

  assert_eq!(authored_colour(colour, false), colour);
  assert!((authored_colour(colour, true) - Vec3::new(1.0, srgb_decoded(0.5), srgb_decoded(0.25))).length() < 1e-6);
}

// A light keeps its strength and has its hue decoded, so two lights stand to each other as the game balanced them: a
// grey keeps its value, a dim light keeps its share of a bright one, and a coloured one its luminance.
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

// The sun and the ambient reach the lit passes as light, their hue decoded and their strength kept, in the physical
// light's units by the key light's gain, so the sun itself stands at its decoded luminance; the shaders are told; the
// fog, the sky's tint and the forward passes' values stay the weather's display values, each pass converting them where
// it lights with them.
#[test]
fn the_lighting_decodes_what_it_lights_with_and_flags_the_shaders() {
  let lighting: RenderLighting = RenderLighting {
    sun_color: Vec3::new(1.0, 0.5, 0.25),
    hemisphere_color: Vec3::splat(0.5),
    ..RenderLighting::default()
  };
  let engine: LightingUniform = lighting_with(&RenderViewOptions::default(), &lighting);
  let physical: LightingUniform = lighting_with(&linear(), &lighting);

  assert_eq!(engine.engine.w, 0.0);
  assert_eq!(physical.engine.w, 1.0);
  let gain: f32 = LightUnits::get_key_gain(engine.sun.truncate());
  let sun: Vec3 = physical.sun.truncate() / PHYSICAL_LIGHT_UNIT;

  assert!((sun - authored_light(engine.sun.truncate(), true) * gain).length() < 1e-5);
  assert!((luminance(sun) - luminance(authored_colour(engine.sun.truncate(), true))).abs() < 1e-5);
  assert_eq!(engine.pre_exposure.z, 1.0);
  assert_eq!(physical.pre_exposure.z, PHYSICAL_LIGHT_UNIT);
  assert_eq!(physical.fog_color, engine.fog_color);
  assert_eq!(physical.sky, engine.sky);
  assert_eq!(physical.forward_sun, engine.forward_sun);
  assert_eq!(physical.forward_hemi, engine.forward_hemi);
}

// The sun's colour and specular weight and the ambient arrive at the pre-exposure, which the shaders are given with the
// last frame's; what the shaders light with themselves (the fog, the sky's tint, the forward passes') does not carry it.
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

// The engine's scene is shown as it is, or by the engine's curve where it holds linear light; linear lighting's by
// its display transform, the engine's curve unless the view asks for another.
#[test]
fn each_view_is_shown_by_its_color_spaces_display_mode() {
  let mut tonemapped: RenderViewOptions = RenderViewOptions::default();

  tonemapped.features.tonemap = RenderTonemapMode::Output;
  assert_eq!(DisplayMode::of(&RenderViewOptions::default()), DisplayMode::AsIs);
  assert_eq!(DisplayMode::of(&tonemapped), DisplayMode::Tonemapped);
  assert_eq!(DisplayMode::of(&linear()), DisplayMode::EngineEncoded);

  for (transform, mode) in [
    (RenderDisplayTransform::Engine, DisplayMode::EngineEncoded),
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

// A light of one in the engine's units is ten thousand cd/m² under linear lighting at its authored levels, the
// weather's lights taking the key light's gain, and has no units under the engine's; at the physical levels the lamps
// come to a thousandth, and the weather's light to what the GPU makes of its sky. The physical exposure starts, and
// holds while it does not adapt, where a daylit exterior's average is shown, raised by the compensation's stops.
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

  // The law exposes a daylit exterior at its daylight scale, and a scene a stop darker by less than a stop more.
  let land: f32 = ExposureHistogramUniform::DAYLIT_LOG;
  let law = |land: f32| ExposureHistogramUniform::get_law_scale(0.0, land);

  assert!((law(land) / daylight - 1.0).abs() < 1e-4);
  assert!((law(land - 1.0) / law(land) - (1.0 - ExposureHistogramUniform::KEPT_SHARE).exp2()).abs() < 1e-4);
}

// The authored levels expose as the engine's own meter does, the sky with the land, by the engine's adaptation and
// moving as far a frame; the physical levels by the law. Held, the authored levels stand at the engine's scale of one:
// the engine's scale raised to the display's power over the light's unit, raised by the compensation.
#[test]
fn the_authored_levels_expose_as_the_engines_meter_does() {
  let settings: RenderExposureSettings = RenderExposureSettings {
    middle_gray: 1.5,
    low_luminance: 0.5,
    amount: 1.0,
    compensation: 0.5,
    ..RenderExposureSettings::default()
  };
  let step: ExposureStep = ExposureStep {
    delta: 0.016,
    engine_blend: 0.3,
    is_snapped: false,
    is_held: false,
  };
  let authored = ExposureHistogramUniform::new(&settings, RenderLightLevel::Authored, step);
  let physical = ExposureHistogramUniform::new(&settings, RenderLightLevel::Physical, step);
  let engine: ExposureUniform = ExposureUniform::new(&settings, 0.3);

  assert_eq!(authored.is_engine_metered, 1.0);
  assert_eq!(physical.is_engine_metered, 0.0);
  assert_eq!(
    (
      authored.engine_target,
      authored.engine_weight,
      authored.engine_floor,
      authored.engine_blend
    ),
    (engine.target_gray, engine.weight, engine.floor_luminance, engine.blend)
  );
  assert!((authored.compensation_scale - 0.5_f32.exp2()).abs() < 1e-6);

  let held: f32 = ExposureHistogramUniform::get_held_scale(RenderLightLevel::Authored, 0.5);

  assert!((held * PHYSICAL_LIGHT_UNIT / 0.5_f32.exp2() - 1.0).abs() < 1e-5);
  assert_eq!(
    ExposureHistogramUniform::get_held_scale(RenderLightLevel::Physical, 0.5),
    ExposureHistogramUniform::get_daylight_scale(0.5)
  );

  // The engine's scale comes back from the authored one as `engine_scale` in `frame/exposure_histogram` takes it.
  for scale in [1.0 / 128.0, 0.6, 1.5, 20.0] {
    let authored: f32 = ExposureHistogramUniform::get_engine_scale(scale, 0.5);
    let engine: f32 = (PHYSICAL_LIGHT_UNIT * authored / 0.5_f32.exp2()).powf(1.0 / 2.2);

    assert!((engine / scale - 1.0).abs() < 1e-4, "{engine} against {scale}");
  }
}

// At the anchored levels each light is decoded over the lights under it: open shade shows the decoded hemisphere and
// ambient, full sun the decoded sum of all three, as the engine's display shows them, and the lights add linearly
// between, so half the sky's visibility gives half the hemisphere's anchored light where the summed decode gives less.
#[test]
fn the_anchored_levels_add_the_lights_the_engines_display_shows_at_their_anchors() {
  let (sun, hemisphere, ambient): (Vec3, Vec3, Vec3) =
    (Vec3::new(1.0, 0.93, 0.85), Vec3::splat(0.4), Vec3::splat(0.07));
  let decoded = |light: Vec3| light.powf(2.2);
  let fill: Vec3 = anchored_light(ambient, Vec3::ZERO);
  let sky: Vec3 = anchored_light(hemisphere, ambient);
  let sunlit: Vec3 = anchored_light(sun, hemisphere + ambient);

  assert!((fill + sky - decoded(hemisphere + ambient)).length() < 1e-5);
  assert!((fill + sky + sunlit - decoded(sun + hemisphere + ambient)).length() < 1e-5);
  assert!(fill.x + sky.x * 0.5 > decoded(hemisphere * 0.5 + ambient).x * 1.5);
  assert_eq!(anchored_light(Vec3::ZERO, ambient), Vec3::ZERO);
}
