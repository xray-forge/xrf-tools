use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

/// The light of a drop before the eye, or the light `answer` reads otherwise: the weather's hemisphere the same in each
/// case, `first` the sky's projected light on the land with `w` one under linear lighting, `second` the sun's colour.
fn run_light(answer: &str, cases: &[(Vec4, Vec4)]) -> Option<Vec<Vec3>> {
  run_gpu_probe(
    "frame/rain",
    &format!(
      "var state: Lighting; \
       state.pre_exposure = vec4<f32>(2.0, 2.0, 8.0, 8.0); \
       state.engine.w = first.w; \
       state.to_sun = vec4<f32>(0.0, 1.0, 0.0, 0.0); \
       state.sun = vec4<f32>(second.rgb, 0.0); \
       state.forward_hemi = vec4<f32>(0.5, 0.45, 0.4, 0.0); \
       state.sky_harmonics[0] = vec4<f32>(first.rgb, 1.0); \
       answer = {answer};"
    ),
    cases,
  )
}

// A drop is as bright as the land's sky lights matter beside it, whatever hemisphere the weather gives the engine's
// forward passes: taken from that, a night's rain stood four times over its land. Under the engine's light it keeps it.
#[test]
fn a_drop_follows_the_light_on_the_land_under_linear_lighting_alone() {
  let (day, night): (Vec3, Vec3) = (Vec3::new(1.0, 0.9, 0.8), Vec3::new(0.01, 0.009, 0.008));
  let cases: [(Vec4, Vec4); 4] = [
    (day.extend(1.0), Vec4::ZERO),
    (night.extend(1.0), Vec4::ZERO),
    (day.extend(0.0), Vec4::ZERO),
    (night.extend(0.0), Vec4::ZERO),
  ];
  let (Some(drop), Some(matter), Some(hemisphere)) = (
    run_light("scattered_light(state, vec3<f32>(0.0, 0.0, -1.0))", &cases),
    run_light("unfacing_light(state, 0.0)", &cases),
    run_light("air_greyed(state.forward_hemi.rgb * 2.0 * light_scale(state))", &cases),
  ) else {
    return;
  };

  assert_eq!(drop[..2], matter[..2], "as matter in the air under linear lighting");
  assert!(
    drop[1].max_element() < drop[0].min_element() * 0.05,
    "the night's {} against the day's {}",
    drop[1],
    drop[0]
  );
  assert_eq!(
    drop[2..],
    hemisphere[2..],
    "the weather's hemisphere under the engine's"
  );
}

// Rain between the eye and the sun glows: a drop sends most of the sun's light on past it.
#[test]
fn a_drop_scatters_the_sun_forwards() {
  let sun: Vec4 = Vec4::new(12.0, 10.0, 7.0, 0.0);
  let cases: [(Vec4, Vec4); 2] = [(Vec4::W, sun), (Vec4::ZERO, sun)];
  let (Some(against), Some(away)) = (
    run_light(
      "scattered_light(state, vec3<f32>(0.0, 1.0, 0.0)) - scattered_light(state, vec3<f32>(1.0, 0.0, 0.0))",
      &cases,
    ),
    run_light(
      "scattered_light(state, vec3<f32>(1.0, 0.0, 0.0)) - scattered_light(state, vec3<f32>(0.0, -1.0, 0.0))",
      &cases,
    ),
  ) else {
    return;
  };

  for (against, away) in against.iter().zip(&away) {
    assert!(
      against.min_element() > away.max_element() && away.min_element() > 0.0,
      "{against} against {away}"
    );
  }
}
