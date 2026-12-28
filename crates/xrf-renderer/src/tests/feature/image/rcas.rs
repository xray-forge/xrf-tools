use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderUpscalingSettings;

use crate::tests::shader::wgsl_probe::run_wgsl_probe;

struct RcasCase {
  ring: [f32; 4],
  e: f32,
  sharpness: f32,
}

// `x` is sharpened as a display-encoded frame, `y` as a linear-light one.
fn sharpen(cases: &[RcasCase]) -> Option<Vec<Vec4>> {
  let probes: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|case| {
      (
        Vec4::new(case.ring[0], case.ring[1], case.e, case.ring[2]),
        Vec4::new(case.ring[3], case.sharpness, 0.0, 0.0),
      )
    })
    .collect();

  run_wgsl_probe(
    "common/rcas",
    "vec4<f32>(
      rcas_sharpen(vec3<f32>(probe.first.x), vec3<f32>(probe.first.y), vec3<f32>(probe.first.z),
        vec3<f32>(probe.first.w), vec3<f32>(probe.second.x), probe.second.y).x,
      rcas_sharpen_held(vec3<f32>(probe.first.x), vec3<f32>(probe.first.y), vec3<f32>(probe.first.z),
        vec3<f32>(probe.first.w), vec3<f32>(probe.second.x), probe.second.y).x,
      0.0, 0.0)",
    &probes,
  )
}

// The reversible tonemap, and its undoing, as `common/rcas` do them.
fn tonemapped(light: f32) -> f32 {
  light / (1.0 + light)
}

fn undone(shown: f32) -> f32 {
  shown / (1.0 - shown).max(1e-4)
}

// A sharpened texel outside the tonemap's range would undo to infinite light.
#[test]
fn rcas_keeps_a_sharpened_texel_within_the_range_it_undoes_from() {
  let default: f32 = RenderUpscalingSettings::default().get_sharpness();
  let mut cases: Vec<RcasCase> = Vec::new();

  for sharpness in [default, 1.0] {
    cases.push(RcasCase {
      ring: [0.05; 4],
      e: 0.9,
      sharpness,
    });
    cases.push(RcasCase {
      ring: [0.5; 4],
      e: 0.02,
      sharpness,
    });
    cases.push(RcasCase {
      ring: [0.05, 0.3, 0.6, 0.1],
      e: 0.95,
      sharpness,
    });
  }

  let Some(answered) = sharpen(&cases) else {
    return;
  };

  for (answer, case) in answered.iter().zip(&cases) {
    let brightest: f32 = case.ring.iter().copied().fold(case.e, f32::max);

    assert!(
      (0.0..=1.0).contains(&answer.x),
      "{} among {:?} at {}: shown {}",
      case.e,
      case.ring,
      case.sharpness,
      answer.x
    );
    assert!(
      answer.y >= 0.0 && undone(answer.y) <= (undone(brightest) * 2.0 + 1.0) * 1.0001,
      "{} among {:?} at {}: {} undone to {} against the brightest tap's {}",
      case.e,
      case.ring,
      case.sharpness,
      answer.y,
      undone(answer.y),
      undone(brightest)
    );
  }
}

#[test]
fn rcas_leaves_a_flat_area_and_crisps_an_edge() {
  let default: f32 = RenderUpscalingSettings::default().get_sharpness();
  let cases: [RcasCase; 3] = [
    RcasCase {
      ring: [0.4; 4],
      e: 0.4,
      sharpness: default,
    },
    RcasCase {
      ring: [0.4; 4],
      e: 0.4,
      sharpness: 1.0,
    },
    RcasCase {
      ring: [0.1; 4],
      e: 0.3,
      sharpness: default,
    },
  ];
  let Some(answered) = sharpen(&cases) else {
    return;
  };

  for answer in &answered[..2] {
    assert!(
      (answer.x - 0.4).abs() < 1e-6 && (answer.y - 0.4).abs() < 1e-6,
      "{answer}"
    );
  }

  assert!(answered[2].x > 0.3 && answered[2].y == answered[2].x, "{}", answered[2]);
}

// The upscale and the present pass sharpen a frame as it is stored, so linear light far above one stays finite and
// display values skip the tonemap.
#[test]
fn rcas_sharpens_a_stored_frame_through_its_own_range() {
  let sharpness: f32 = RenderUpscalingSettings::default().get_sharpness();
  let lights: [(f32, f32); 3] = [(0.2, 0.5), (0.05, 40.0), (900.0, 0.01)];
  let probes: Vec<(Vec4, Vec4)> = lights
    .iter()
    .flat_map(|&(ring, e)| [(ring, e, 1.0), (tonemapped(ring), tonemapped(e), 0.0)])
    .map(|(ring, e, linear)| (Vec4::new(ring, e, sharpness, linear), Vec4::ZERO))
    .collect();
  let Some(answered) = run_wgsl_probe(
    "common/rcas",
    "vec4<f32>(
      rcas_sharpen_stored(vec3<f32>(probe.first.x), vec3<f32>(probe.first.x), vec3<f32>(probe.first.y),
        vec3<f32>(probe.first.x), vec3<f32>(probe.first.x), probe.first.z, probe.first.w > 0.5).x,
      rcas_sharpen(vec3<f32>(probe.first.x), vec3<f32>(probe.first.x), vec3<f32>(probe.first.y),
        vec3<f32>(probe.first.x), vec3<f32>(probe.first.x), probe.first.z).x,
      0.0, 0.0)",
    &probes,
  ) else {
    return;
  };

  for (&[light, display], &(ring, e)) in answered.as_chunks::<2>().0.iter().zip(&lights) {
    let room: f32 = f32::midpoint(1.0, tonemapped(ring.max(e)));
    let expected: f32 = undone(display.y.clamp(0.0, room));

    assert_eq!(display.x, display.y, "{e} among {ring} in display values");
    assert!(
      (light.x - expected).abs() <= expected * 1e-3 + 1e-4,
      "{e} among {ring}: {} against {expected}",
      light.x
    );
  }
}
