use std::f32::consts::PI;

use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  RenderColorSpace, RenderFogColour, RenderLightLevel, RenderLighting, RenderViewOptions, luminance,
};

use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::exposure_metering::ExposureMetering;
use crate::feature::image::exposure::adaptation::pre_exposure::PreExposure;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::weather::sky::irradiance::sky_level_uniform::SkyLevelUniform;
use crate::lighting::srgb::anchored_light;
use crate::lighting::unit::daylight::Daylight;
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::picture_law::PictureLaw;
use crate::tests::shader::gpu_probe::run_gpu_probe;

/// The authored hemisphere's zenith and first coefficient, its ambient and the look's hemisphere scale in every case.
const ZENITH: Vec3 = Vec3::new(0.3, 0.35, 0.45);
const EVEN: Vec3 = Vec3::new(0.6, 0.5, 0.7);
const AMBIENT: Vec3 = Vec3::new(0.07, 0.06, 0.08);
const HEMI: f32 = 2.0;
/// The sun as the weather authors it, the light's scale and the fog's share the anchored levels are asked for.
const SUN: Vec3 = Vec3::new(1.0, 0.93, 0.85);
const SCALE: f32 = 16.0;
const FOG_SHARE: f32 = 0.5;

fn wgsl(value: Vec3) -> String {
  format!("vec3<f32>({:?}, {:?}, {:?})", value.x, value.y, value.z)
}

/// The levelled lighting's `answer` in each case, `first` the projected sky's first coefficient and `second` its second,
/// the levels as `setup` asks them; none without a GPU.
fn run_levels(setup: &str, answer: &str, cases: &[(Vec4, Vec4)]) -> Option<Vec<Vec3>> {
  run_gpu_probe(
    "frame/sky_irradiance",
    &format!(
      "var state: Lighting; \
       var level: SkyLevel; \
       var sky: ProjectedSky; \
       state.engine.w = 1.0; \
       state.pre_exposure = vec4<f32>(2.0, 2.0, 8.0, 8.0); \
       state.sky_reflected = vec4<f32>(1.0, 1.0, 1.0, 0.0); \
       state.pictures.x = 1.0; \
       state.sun = vec4<f32>(3.0); \
       level.ambient = vec4<f32>({}, {HEMI:?}); \
       level.fog_share = {FOG_SHARE:?}; \
       sky.harmonics[0] = first.rgb; \
       sky.harmonics[1] = second.rgb; \
       sky.authored = {}; \
       sky.authored_zenith = {}; \
       {setup} \
       let lit: Lighting = levelled_lighting(state, level, sky); \
       answer = {answer};",
      wgsl(AMBIENT),
      wgsl(EVEN),
      wgsl(ZENITH),
    ),
    cases,
  )
}

/// What makes the light anchored under `SUN`.
fn anchored() -> String {
  let sun: String = wgsl(SUN);

  format!("state.environment.w = 1.0; state.summed_light = vec4<f32>(0.0, {sun});")
}

fn assert_close(found: Vec3, expected: Vec3, what: &str) {
  assert!(
    (found - expected).abs().max_element() <= expected.abs().max_element() * 1e-3 + 1e-6,
    "{what}: {found} against {expected}"
  );
}

/// What the levelled lighting lights a level surface facing up by.
const LIT_ZENITH: &str = "sky_irradiance_at(lit, vec3<f32>(0.0, 1.0, 0.0)) / light_scale(lit)";

/// A sky of a colour with more light from above, one lacking a channel, and one drawn black.
const SKIES: [(Vec4, Vec4); 3] = [
  (Vec4::new(1.0, 0.5, 0.2, 0.0), Vec4::new(0.4, 0.2, 0.1, 0.0)),
  (Vec4::new(1.0, 0.5, 0.0, 0.0), Vec4::new(0.4, 0.2, 0.0, 0.0)),
  (Vec4::ZERO, Vec4::ZERO),
];

// At the authored levels the sky's irradiance keeps its shape but gives a level surface facing up what the authored
// hemisphere gives it, in its colour, each channel its own: an orange sunset sky lights the shade in the game's blue,
// and a top-heavy sky lights level ground no brighter than the game's. A channel the sky lacks stays finite, and a sky
// too dark to have a shape lights evenly at the authored hemisphere's first coefficient. The sun, the reflections and
// the fog are left as they stand.
#[test]
fn the_authored_levels_light_the_shade_in_the_authored_hemispheres_colour() {
  let run = |answer: &str| run_levels("state.summed_light.x = 0.5;", answer, &SKIES);
  let (Some(zenith), Some(even), Some(second), Some(sun), Some(reflected)) = (
    run(LIT_ZENITH),
    run("lit.sky_harmonics[0].rgb"),
    run("lit.sky_harmonics[1].rgb"),
    run("lit.sun.rgb"),
    run("lit.sky_reflected.xyw"),
  ) else {
    return;
  };

  assert_close(zenith[0], ZENITH, "level ground");
  assert_close(second[0] / even[0], Vec3::new(0.4, 0.4, 0.5), "the sky's shape");
  assert_eq!(second[1].z, 0.0, "a channel the sky lacks");
  assert_eq!(even[2], EVEN, "a dark sky's even light");
  assert_eq!(second[2], Vec3::ZERO, "a dark sky's shape");
  assert_eq!(sun, [Vec3::splat(3.0); 3]);
  assert_eq!(reflected, [Vec3::new(1.0, 1.0, 0.0); 3]);
}

// At the anchored levels the harmonics bring a level surface facing up to the hemisphere's light over the ambient, the
// sun stands over both with the specular of its light, the sky's reflections take the harmonics' scale, and the fog its
// share of the sky's colour: a sky too dark to have a shape is no sky to colour either by.
#[test]
fn the_anchored_levels_stand_the_sun_over_the_hemisphere_of_the_frames_sky() {
  let run = |answer: &str| run_levels(&anchored(), answer, &SKIES);
  let (Some(zenith), Some(even), Some(sun), Some(specular), Some(reflected), Some(fog)) = (
    run(LIT_ZENITH),
    run("lit.sky_harmonics[0].rgb"),
    run("lit.sun.rgb"),
    run("vec3<f32>(lit.sun.w)"),
    run("lit.sky_reflected.rgb"),
    run("vec3<f32>(lit.sky_reflected.w)"),
  ) else {
    return;
  };
  let sky: Vec3 = anchored_light(ZENITH, AMBIENT);
  let sunlit: Vec3 = anchored_light(SUN, ZENITH + AMBIENT) * SCALE;

  assert_close(zenith[0], sky, "level ground");
  assert_close(reflected[0], even[0] / SKIES[0].0.truncate(), "the reflections' scale");
  assert_close(even[2], EVEN * sky / ZENITH, "a dark sky's even light");
  assert_eq!(reflected[2], Vec3::ONE, "a dark sky's reflections");
  assert_eq!([fog[0].x, fog[2].x], [FOG_SHARE, 0.0]);

  for (sun, specular) in sun.iter().zip(&specular) {
    assert_close(*sun, sunlit, "the sun");
    assert_close(*specular, Vec3::splat(4.0 * sunlit.element_sum() / 3.0), "its specular");
  }
}

/// A view's options at the physical levels.
fn physical() -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.features.color_space = RenderColorSpace::Linear;
  options.features.light_level = RenderLightLevel::Physical;

  options
}

fn exposed(current: f32, land: Option<f32>) -> ExposureDecisions {
  ExposureDecisions {
    is_adapting: true,
    pre_exposure: PreExposure {
      current,
      previous: current,
    },
    metering: ExposureMetering {
      land,
      ..ExposureMetering::default()
    },
  }
}

// At the physical levels the sky keeps its own light, by the look's hemisphere scale, in the unit that has it light a
// level surface as the world's sky does; a sky giving no light leaves the unit as it stands.
#[test]
fn the_physical_levels_bring_the_sky_to_the_worlds() {
  let illuminance: f32 = 12_000.0;
  let law: Vec4 = PictureLaw::of(&physical(), &RenderLighting::default(), &exposed(2.0, None)).to_vec4();
  let setup: String = format!(
    "state.pictures.y = 1.0; level.sky_illuminance = {illuminance:?}; \
     level.picture_law = vec4<f32>({:?}, {:?}, {:?}, {:?});",
    law.x, law.y, law.z, law.w
  );
  let run = |answer: &str| run_levels(&setup, answer, &SKIES);
  let (Some(first), Some(zenith), Some(units)) = (
    run("lit.sky_harmonics[0].rgb"),
    run(LIT_ZENITH),
    run("vec3<f32>(light_unit(lit), picture_share(lit), 0.0)"),
  ) else {
    return;
  };

  assert_eq!(first[0], SKIES[0].0.truncate() * HEMI);
  assert!((PI * luminance(zenith[0]) * units[0].x / illuminance - 1.0).abs() < 1e-3);
  assert_eq!(units[2].x, 8.0, "a sky giving no light");

  // Nothing metered, the pictures take the whole of the pre-exposure.
  for units in units {
    assert!((units.y - 1.0).abs() < 1e-3, "{units}");
  }
}

// At the physical levels a night's land, lifted past the authored law, leaves its pictures shown as the law exposes that
// land in the authored levels' units, whatever the unit the sky gives the weather's light, the law's bounds held.
#[test]
fn the_pictures_show_as_the_authored_law_shows_them() {
  let (options, lighting): (RenderViewOptions, RenderLighting) = (physical(), RenderLighting::default());
  let gain: f32 = LightUnits::get_key_gain(lighting.get_sun_color(&options.features.light_scales));

  for land in [-6.0, 9.0, 40.0] {
    let law: Vec4 = PictureLaw::of(&options, &lighting, &exposed(64.0, Some(land))).to_vec4();
    let units: [f32; 2] = [0.5, 9_000.0];
    let Some(shown) = run_gpu_probe(
      "frame/sky_irradiance",
      "var state: Lighting; \
       var level: SkyLevel; \
       state.pre_exposure = vec4<f32>(64.0, 64.0, 1.0, 1.0); \
       state.pictures.y = 1.0; \
       level.picture_law = first; \
       let lit: Lighting = lighting_in_unit(state, level, second.x); \
       answer = vec3<f32>(light_scale(lit) * picture_share(lit), light_unit(lit), 0.0);",
      &units.map(|unit| (law, Vec4::splat(unit))),
    ) else {
      return;
    };

    for (unit, shown) in units.into_iter().zip(shown) {
      let authored: f32 = land + (PHYSICAL_LIGHT_UNIT * gain / unit).log2();
      let expected: f32 = PHYSICAL_LIGHT_UNIT * ExposureHistogramUniform::get_law_scale(0.0, authored);

      assert_eq!(shown.y, unit);
      assert!(
        (shown.x / expected - 1.0).abs() < 1e-2,
        "a land of {land} at {unit}: {} against {expected}",
        shown.x
      );
    }
  }
}

// The levels' uniform carries the look's hemisphere scale, the fog's share of the sky's colour the view asks for, and
// the world's sky at the physical levels alone.
#[test]
fn the_levels_take_the_views_look() {
  let lighting: RenderLighting = RenderLighting::default();
  let mut options: RenderViewOptions = physical();
  let daylight: Daylight = Daylight::of(&lighting, 0.0);
  let mut frame: LightingFrame = LightingFrame {
    exposure: ExposureDecisions::default(),
    display: Vec4::ZERO,
    light_units: LightUnits::of(&options, &lighting),
    daylight: Some(daylight),
    sky_blend: 0.0,
    is_irradiance_up: false,
    cloud_drift: Vec4::ZERO,
    sun_sprite: Vec4::ZERO,
  };

  options.features.light_scales.hemi = HEMI;

  for (colour, share) in [
    (RenderFogColour::Weather, 0.0),
    (RenderFogColour::Blend, 0.5),
    (RenderFogColour::Sky, 1.0),
  ] {
    options.features.fog.colour = colour;
    assert_eq!(SkyLevelUniform::new(&options, &lighting, &frame).fog_share, share);
  }

  let level: SkyLevelUniform = SkyLevelUniform::new(&options, &lighting, &frame);

  assert_eq!(level.ambient.w, HEMI);
  assert_eq!(level.sky_illuminance, daylight.sky);

  frame.daylight = None;
  assert_eq!(SkyLevelUniform::new(&options, &lighting, &frame).sky_illuminance, 0.0);
}
