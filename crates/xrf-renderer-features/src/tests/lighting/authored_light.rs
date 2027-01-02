use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{get_light_specular, luminance};
use xrf_renderer_scene::{anchored_light, authored_light, srgb_decoded};

use crate::tests::shader::gpu_probe::run_gpu_probe;

fn run(body: &str, cases: &[(Vec4, Vec4)]) -> Option<Vec<Vec3>> {
  run_gpu_probe("common/image_based_lighting", body, cases)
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

// The gain selects the authored levels, where the sky's light is the square of display values, decoded per channel. No
// gain selects the physical levels, where the cubes and the colour's hue are decoded.
#[test]
fn the_authored_sky_light_is_the_display_encoded_square_decoded_per_channel() {
  let colour: Vec3 = Vec3::new(0.6, 0.5, 0.35);
  let irradiance: Vec3 = Vec3::new(0.7, 0.8, 0.9);
  let gain: f32 = 1.87;
  let Some(shown) = run(
    "answer = physical_sky_light(first.rgb, second.rgb, first.w);",
    &[
      (colour.extend(gain), irradiance.extend(0.0)),
      (colour.extend(0.0), irradiance.extend(0.0)),
    ],
  ) else {
    return;
  };
  let encoded: Vec3 = colour * irradiance / gain;

  assert_close(shown[0], authored_light(encoded * encoded, true) * gain, "authored");
  assert_close(
    shown[0] / shown[0].x,
    decoded(encoded * encoded / (encoded.x * encoded.x)),
    "authored hue",
  );
  assert_close(shown[1], authored_light(colour, true) * decoded(irradiance), "physical");
}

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

// The specular is added to the diffuse in display values, before the display decodes the sum.
#[test]
fn the_authored_specular_joins_the_diffuse_in_display_values() {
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

// Matter without a facing takes a quarter of the sun that a surface facing it takes, and none in its shadow.
#[test]
fn matter_with_no_facing_is_as_bright_as_level_ground_and_greyer() {
  let state: &str = "var state: Lighting; \
     state.pre_exposure = vec4<f32>(2.0, 2.0, 8.0, 8.0); \
     state.shading.w = 1.0; \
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

fn encoded_sum(shade: f32, added: Vec3) -> Vec3 {
  decoded(Vec3::splat(shade) + added)
}

/// The average meter reads twice the eight-bit high part, capped at one, by its luminance weights over the high range.
fn average_reading(high: Vec3) -> f32 {
  let held: Vec3 = (high.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).round() / 255.0;

  (held * 2.0).min(Vec3::ONE).dot(Vec3::new(0.3, 0.38, 0.22)) * 9.0
}

#[test]
fn the_authored_scene_is_metered_as_the_high_part() {
  let colour: Vec3 = Vec3::new(0.4, 0.3, 0.2);
  let picture: Vec3 = Vec3::new(0.6, 0.7, 0.85);
  let cases: [(Vec4, Vec4); 3] = [
    (colour.extend(1.3), Vec4::ZERO),
    (colour.extend(16.0), Vec4::ZERO),
    (picture.extend(1.0), Vec4::ONE),
  ];
  let Some(read) = run(
    "let land: vec3<f32> = srgb_encoded(srgb_decoded(first.rgb * first.w)); \
     answer = vec3<f32>(average_metered_shown(select(land, first.rgb, second.w > 0.5)));",
    &cases,
  ) else {
    return;
  };

  for (shown, expected, case) in [
    (read[0].x, average_reading(colour * 1.3 / 9.0), "land"),
    (read[1].x, average_reading(colour * 16.0 / 9.0), "bright land"),
    (read[2].x, average_reading(picture / 9.0), "sky"),
  ] {
    assert!((shown - expected).abs() < 1e-3, "{case}: {shown} against {expected}");
  }
}
