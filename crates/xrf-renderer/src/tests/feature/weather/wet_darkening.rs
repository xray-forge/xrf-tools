//! Darkening of a surface's colour by rain on the GPU, from the wet patch's packed wetness to the albedo's factor.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// A surface in rain: its wetness, the brightness of its albedo and its gloss, under an engine that is the extended one
/// or not, with traced reflections or without.
#[derive(Clone, Copy)]
struct WetCase {
  wetness: f32,
  brightness: f32,
  gloss: f32,
  is_extended: bool,
  is_traced: bool,
}

impl WetCase {
  /// Wetness of the level in every case.
  const LEVEL_WET: f32 = 0.8;

  /// Returns the albedo's factor that the original engine draws.
  fn get_engine_factor(&self) -> f32 {
    let darker: f32 = 1.0 - (self.wetness * self.brightness).sqrt();

    if self.is_extended {
      darker + Self::LEVEL_WET * 0.5
    } else {
      darker.max(0.5)
    }
  }
}

/// Returns the albedo's factor of each case, or `None` without a GPU.
fn darken(cases: &[WetCase]) -> Option<Vec<f32>> {
  let cases: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|case| {
      (
        Vec4::new(case.wetness, case.brightness, case.gloss, WetCase::LEVEL_WET),
        Vec4::new(
          f32::from(u8::from(case.is_extended)),
          f32::from(u8::from(case.is_traced)),
          0.0,
          0.0,
        ),
      )
    })
    .collect();
  let answers: Vec<Vec3> = run_gpu_probe(
    "common/wet_darkening",
    "let packed: f32 = darkening_wetness(first.x, first.x * first.y, first.z, second.y > 0.5);

  answer = vec3<f32>(wet_darkening(packed, first.w, second.x > 0.5, second.y > 0.5), 0.0, 0.0);",
    &cases,
  )?;

  Some(answers.iter().map(|answer| answer.x).collect())
}

/// Returns dark, middling and bright surfaces, from dry to soaked, under both engines.
fn get_cases(gloss: f32, is_traced: bool) -> Vec<WetCase> {
  [0.0_f32, 0.4, 1.0]
    .iter()
    .flat_map(|wetness| [0.02_f32, 0.2, 0.7].map(|brightness| (*wetness, brightness)))
    .flat_map(|(wetness, brightness)| {
      [false, true].map(|is_extended| WetCase {
        wetness,
        brightness,
        gloss,
        is_extended,
        is_traced,
      })
    })
    .collect()
}

#[test]
fn a_wet_surface_darkens_as_the_engine_does_without_traced_reflections() {
  let cases: Vec<WetCase> = get_cases(0.1, false);
  let Some(factors) = darken(&cases) else {
    return;
  };

  for (factor, case) in factors.iter().zip(&cases) {
    let expected: f32 = case.get_engine_factor();

    assert!(
      (factor - expected).abs() < 1e-4,
      "{factor}, the engine's {expected}, at {} of {}",
      case.wetness,
      case.brightness
    );
  }
}

#[test]
fn a_porous_surface_darkens_alike_on_both_engines_where_the_reflections_trace() {
  let cases: Vec<WetCase> = get_cases(0.1, true);
  let Some(factors) = darken(&cases) else {
    return;
  };

  for (factor, case) in factors.iter().zip(&cases) {
    let expected: f32 = 1.0 - 0.25 * case.wetness;

    assert!(
      (factor - expected).abs() < 1e-4,
      "{factor}, not {expected}, at {} of {}",
      case.wetness,
      case.brightness
    );
  }
}

#[test]
fn a_glossy_surface_keeps_its_colour_where_the_reflections_trace() {
  let Some(factors) = darken(&get_cases(0.6, true)) else {
    return;
  };

  assert!(factors.iter().all(|factor| *factor == 1.0), "{factors:?}");
}
