use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{get_light_specular, luminance};

use crate::lighting::srgb::{anchored_light, authored_light, srgb_decoded};
use crate::tests::shader::gpu_probe::run_gpu_probe;

/// What the GPU answers each case of `common/hmodel`'s functions with under `body`: a case is two vectors, `first`
/// and `second`, and the body sets `answer`.
fn run(body: &str, cases: &[(Vec4, Vec4)]) -> Option<Vec<Vec3>> {
  run_gpu_probe("common/hmodel", body, cases)
}

fn assert_close(actual: Vec3, expected: Vec3, case: &str) {
  assert!(
    (actual - expected).abs().max_element() <= expected.abs().max_element() * 1e-4 + 1e-7,
    "{case}: {actual} against {expected}"
  );
}

fn decoded(value: Vec3) -> Vec3 {
  Vec3::new(srgb_decoded(value.x), srgb_decoded(value.y), srgb_decoded(value.z))
}

// At the authored levels (a gain) the hemisphere is the engine's own square in the engine's units, its hue decoded per
// channel: its luminance the square's, its channels standing at the fourth-and-more power of the engine's colour, as
// the display decodes the square; at the physical levels (no gain) the cubes decoded and the colour's hue.
#[test]
fn the_authored_hemisphere_is_the_engines_square_decoded_per_channel() {
  let colour: Vec3 = Vec3::new(0.6, 0.5, 0.35);
  let irradiance: Vec3 = Vec3::new(0.7, 0.8, 0.9);
  let gain: f32 = 1.87;
  let Some(shown) = run(
    "answer = physical_hemisphere(first.rgb, second.rgb, first.w);",
    &[
      (colour.extend(gain), irradiance.extend(0.0)),
      (colour.extend(0.0), irradiance.extend(0.0)),
    ],
  ) else {
    return;
  };
  let engine: Vec3 = colour * irradiance / gain;

  assert_close(shown[0], authored_light(engine * engine, true) * gain, "authored");
  assert_close(
    shown[0] / shown[0].x,
    decoded(engine * engine / (engine.x * engine.x)),
    "authored hue",
  );
  assert_close(shown[1], authored_light(colour, true) * decoded(irradiance), "physical");
}

// The shaders anchor a light over the lights under it as the CPU does (`anchored_light`), as the anchored levels'
// hemisphere stand-in takes it over the ambient: nothing over nothing, and the decode of the sum less the decode of
// what lies under.
#[test]
fn the_shaders_anchor_a_light_as_the_cpu_does() {
  let pairs: [(Vec3, Vec3); 3] = [
    (Vec3::new(0.3, 0.35, 0.4), Vec3::new(0.05, 0.06, 0.08)),
    (Vec3::new(0.9, 0.8, 0.6), Vec3::ZERO),
    (Vec3::ZERO, Vec3::splat(0.2)),
  ];
  let cases: Vec<(Vec4, Vec4)> = pairs
    .iter()
    .map(|(light, under)| (light.extend(0.0), under.extend(0.0)))
    .collect();
  let Some(anchored) = run("answer = anchored_light(first.rgb, second.rgb);", &cases) else {
    return;
  };

  for (shown, (light, under)) in anchored.iter().zip(pairs) {
    assert_close(*shown, anchored_light(light, under), &format!("{light} over {under}"));
  }
}

// A light's authored display value comes back from the light `srgb_light` made of it, whatever its strength, as the
// froxels take a lamp's colour back to gather its shafts as the engine does.
#[test]
fn srgb_light_authored_undoes_srgb_light() {
  let colours: [Vec3; 3] = [
    Vec3::new(1.0, 0.6, 0.3),
    Vec3::new(0.2, 0.25, 0.4) * 3.0,
    Vec3::new(0.5, 0.5, 0.5),
  ];
  let cases: Vec<(Vec4, Vec4)> = colours.iter().map(|colour| (colour.extend(0.0), Vec4::ZERO)).collect();
  let Some(shown) = run("answer = srgb_light_authored(srgb_light(first.rgb));", &cases) else {
    return;
  };

  for (shown, colour) in shown.iter().zip(colours) {
    assert_close(*shown, colour, &format!("{colour}"));
  }
}

// At the authored levels the lights' specular joins the diffuse in display values, as the engine adds them before its
// display decodes the sum: the engine's specular weight over its colour, tinted by the lights' colour where the
// extended engine tints it, both back in the engine's units. A dim moon's broad lobe over a dark wet surface then adds
// what the engine's display shows of it, a sliver of what it added as light.
#[test]
fn the_authored_specular_joins_the_diffuse_as_the_engine_adds_it() {
  let (scale, gain): (f32, f32) = (64.0, 2.0);
  let unit: f32 = scale * gain;
  let moon: Vec3 = Vec3::splat(0.1);
  let gloss: f32 = 0.8;
  let glossed: f32 = gloss * get_light_specular(moon, false) * unit;
  let shade: f32 = 0.05;
  let lit: Vec3 = Vec3::splat(srgb_decoded(shade) * scale);
  let light: Vec3 = authored_light(moon, true) * unit;
  let body = |is_tinted: bool| {
    format!("answer = summed_specular(first.rgb, second.rgb, first.w, {scale:?}, second.w, {is_tinted});")
  };
  let cases: [(Vec4, Vec4); 1] = [(lit.extend(glossed), light.extend(gain))];
  let (Some(tinted), Some(white)) = (run(&body(true), &cases), run(&body(false), &cases)) else {
    return;
  };
  let joined = |added: Vec3| encoded_sum(shade, added) * scale;

  assert_close(tinted[0], joined(moon * glossed / unit), "tinted");
  assert_close(white[0], joined(Vec3::splat(glossed / unit)), "white");
  assert!(
    (tinted[0] - lit).max_element() * 50.0 < glossed,
    "the moon's specular {} against {glossed} added as light",
    (tinted[0] - lit).max_element()
  );
}

// Matter with no facing takes the sky's light and the ambient as level ground under it does, as bright and mostly grey,
// and of the sun a quarter of what a surface facing it takes, none in its shadow. At the authored levels (a gain) their
// sum is decoded once, as a surface's is.
#[test]
fn matter_with_no_facing_is_as_bright_as_level_ground_and_greyer() {
  let state: &str = "var state: Lighting; \
     state.pre_exposure = vec4<f32>(2.0, 2.0, 8.0, 8.0); \
     state.engine.w = 1.0; \
     state.summed_light.x = second.w; \
     state.sun = vec4<f32>(first.rgb, 0.0); \
     state.ambient = vec4<f32>(second.rgb, 0.0); \
     state.sky_harmonics[0] = vec4<f32>(1.3, 1.0, 0.9, 1.0) * vec4<f32>(vec3<f32>(first.w), 1.0); \
     state.sky_harmonics[1] = vec4<f32>(0.5, 0.35, 0.3, 0.0) * first.w; \
     state.sky_harmonics[3] = vec4<f32>(0.1, 0.05, 0.02, 0.0) * first.w;";
  let ground: &str = "let ground: vec3<f32> = sky_irradiance_at(state, vec3<f32>(0.0, 1.0, 0.0)) + state.ambient.rgb;";
  let sun: Vec3 = Vec3::new(12.0, 10.0, 7.0);
  let ambient: Vec3 = Vec3::new(0.4, 0.5, 0.6);
  let cases: [(Vec4, Vec4); 4] = [
    (sun.extend(0.0), Vec4::ZERO),
    (Vec3::ZERO.extend(1.0), ambient.extend(0.0)),
    (sun.extend(1.0), ambient.extend(0.0)),
    (sun.extend(1.0), ambient.extend(1.9)),
  ];
  let run_light = |answer: &str| run(&format!("{state} {answer}"), &cases);
  let (Some(sunlit), Some(shadowed), Some(ground), Some(summed)) = (
    run_light("answer = unfacing_light(state, 1.0);"),
    run_light("answer = unfacing_light(state, 0.0);"),
    run_light(&format!("{ground} answer = ground;")),
    run_light(&format!(
      "{ground} answer = authored_diffuse(state, air_greyed(ground) + \
         state.sun.rgb * 0.25);"
    )),
  ) else {
    return;
  };
  let tint = |light: Vec3| (light.max_element() - light.min_element()) / luminance(light);

  assert_close(sunlit[0], sun * 0.25, "the sun alone");
  assert_eq!(shadowed[0], Vec3::ZERO, "the sun alone, in its shadow");
  assert!(
    (luminance(shadowed[1]) - luminance(ground[1])).abs() < luminance(ground[1]) * 1e-3,
    "as bright as level ground: {} against {}",
    shadowed[1],
    ground[1]
  );
  assert!(
    tint(shadowed[1]) < tint(ground[1]) * 0.5,
    "greyer than the ground: {}",
    shadowed[1]
  );
  assert_close(sunlit[2], summed[2], "summed as light");
  assert_close(sunlit[3], summed[3], "decoded once at the authored levels");
}

/// The light a display value `shade` shows with `added` summed onto it in display values.
fn encoded_sum(shade: f32, added: Vec3) -> Vec3 {
  decoded(Vec3::splat(shade) + added)
}

/// What the engine's meter reads off a texel of its eight-bit high part holding `high`: twice it, held to one, by
/// `LUMINANCE_VECTOR`, over `def_hdr`.
fn engine_reading(high: Vec3) -> f32 {
  let held: Vec3 = (high.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).round() / 255.0;

  (held * 2.0).min(Vec3::ONE).dot(Vec3::new(0.3, 0.38, 0.22)) * 9.0
}

// The authored levels meter as the engine does: a texel of their scene, the engine's display values decoded at the
// engine-equivalent scale, encoded reads as the engine's meter reads that colour exposed by the scale, saturating as
// its eight bits do; the sky, as the display shows it, reads as the engine's high part holds the sky as drawn.
#[test]
fn the_authored_scene_is_metered_as_the_engines_high_part() {
  let colour: Vec3 = Vec3::new(0.4, 0.3, 0.2);
  let picture: Vec3 = Vec3::new(0.6, 0.7, 0.85);
  let cases: [(Vec4, Vec4); 3] = [
    (colour.extend(1.3), Vec4::ZERO),
    (colour.extend(16.0), Vec4::ZERO),
    (picture.extend(1.0), Vec4::ONE),
  ];
  let Some(read) = run(
    "let land: vec3<f32> = srgb_encoded(srgb_decoded(first.rgb * first.w)); \
     answer = vec3<f32>(engine_metered_shown(select(land, first.rgb, second.w > 0.5)));",
    &cases,
  ) else {
    return;
  };

  for (shown, expected, case) in [
    (read[0].x, engine_reading(colour * 1.3 / 9.0), "land"),
    (read[1].x, engine_reading(colour * 16.0 / 9.0), "bright land"),
    (read[2].x, engine_reading(picture / 9.0), "sky"),
  ] {
    assert!((shown - expected).abs() < 1e-3, "{case}: {shown} against {expected}");
  }
}
