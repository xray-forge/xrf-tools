//! Darkening of a surface's colour by rain on the GPU, from the wet patch's packed wetness to the albedo's factor.

use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// A surface in rain: its wetness, the brightness of its albedo and its gloss, the least share of its colour that it
/// keeps and the share it gains, with traced reflections or without.
#[derive(Clone, Copy)]
struct WetCase {
  wetness: f32,
  brightness: f32,
  gloss: f32,
  least: f32,
  gain: f32,
  is_traced: bool,
}

/// Returns the albedo's factor of each case, or `None` without a GPU.
fn darken(cases: &[WetCase]) -> Option<Vec<f32>> {
  let cases: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|case| {
      (
        Vec4::new(case.wetness, case.brightness, case.gloss, 0.0),
        Vec4::new(case.least, case.gain, f32::from(u8::from(case.is_traced)), 0.0),
      )
    })
    .collect();
  let answers: Vec<Vec3> = run_gpu_probe(
    "common/wet_darkening",
    "let packed: f32 = darkening_wetness(first.x, first.x * first.y, first.z, second.z > 0.5);

  answer = vec3<f32>(wet_darkening(packed, second.x, second.y), 0.0, 0.0);",
    &cases,
  )?;

  Some(answers.iter().map(|answer| answer.x).collect())
}

/// Returns dark, middling and bright surfaces, from dry to soaked, that keep and gain each pair of `shares`.
fn get_cases(gloss: f32, shares: &[(f32, f32)], is_traced: bool) -> Vec<WetCase> {
  [0.0_f32, 0.4, 1.0]
    .iter()
    .flat_map(|wetness| [0.02_f32, 0.2, 0.7].map(|brightness| (*wetness, brightness)))
    .flat_map(|(wetness, brightness)| {
      shares.iter().map(move |(least, gain)| WetCase {
        wetness,
        brightness,
        gloss,
        least: *least,
        gain: *gain,
        is_traced,
      })
    })
    .collect()
}

#[test]
fn a_wet_surface_darkens_by_its_brightness_to_its_least_share_without_traced_reflections() {
  let cases: Vec<WetCase> = get_cases(0.1, &[(0.5, 0.0), (0.0, 0.4)], false);
  let Some(factors) = darken(&cases) else {
    return;
  };

  for (factor, case) in factors.iter().zip(&cases) {
    let expected: f32 = (1.0 - (case.wetness * case.brightness).sqrt() + case.gain).max(case.least);

    assert!(
      (factor - expected).abs() < 1e-4,
      "{factor}, not {expected}, at {} of {}",
      case.wetness,
      case.brightness
    );
  }
}

#[test]
fn a_porous_surface_darkens_alike_whatever_its_least_share_where_the_reflections_trace() {
  let cases: Vec<WetCase> = get_cases(0.1, &[(0.5, 0.0), (0.0, 0.0)], true);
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
  let Some(factors) = darken(&get_cases(0.6, &[(0.5, 0.0)], true)) else {
    return;
  };

  assert!(factors.iter().all(|factor| *factor == 1.0), "{factors:?}");
}
