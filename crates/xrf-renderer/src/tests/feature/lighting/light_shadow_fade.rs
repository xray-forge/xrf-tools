use xrf_math::glam::{Vec3, Vec4};

use crate::tests::shader::gpu_probe::run_gpu_probe;

// Every path that shadows a light, by atlas or traced, uses the fade of the face the point is in: by the direction's
// longest axis for a point light, the only one for a spot.
#[test]
fn a_shadowed_light_fades_by_the_face_a_point_stands_in() {
  const POINT: f32 = -1.0;
  const SPOT: f32 = 0.5;

  let Some(answers) = run_gpu_probe(
    "common/local_lights",
    "var record: LightRecord;
  record.axis.w = first.w;
  record.faces[0].w = 0.1;
  record.faces[1].w = 0.2;
  record.faces[2].w = 0.3;
  record.faces[3].w = 0.4;
  record.faces[4].w = 0.5;
  record.faces[5].w = 0.6;
  answer = vec3<f32>(shadow_fade(record, first.xyz));",
    &[
      (Vec4::new(3.0, 1.0, -2.0, POINT), Vec4::ZERO),
      (Vec4::new(-3.0, 1.0, 2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 3.0, -2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, -3.0, 2.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, -2.0, 3.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 2.0, -3.0, POINT), Vec4::ZERO),
      (Vec4::new(1.0, 2.0, -3.0, SPOT), Vec4::ZERO),
    ],
  ) else {
    return;
  };
  let fades: Vec<f32> = answers.iter().map(|answer: &Vec3| answer.x).collect();

  assert_eq!(fades, [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.1]);
}

// The filter compares each texel with the surface's own depth there, so the slope has to follow the map's rows, which
// run down, as well as its columns.
#[test]
fn a_planes_inverse_depth_changes_across_a_map_by_its_slope() {
  let floor: Vec3 = Vec3::Y;
  let tilted: Vec3 = Vec3::new(0.3, 0.8, -0.2).normalize();
  let cases: [(Vec4, Vec4); 4] = [
    (Vec4::new(0.0, -1.0, 1.0, 0.0), floor.extend(0.0)),
    (Vec4::new(0.7, -1.0, 3.0, 0.0), floor.extend(0.0)),
    (Vec4::new(-0.4, -1.0, 1.5, 0.0), tilted.extend(0.0)),
    (Vec4::new(0.5, 0.2, 2.0, 0.0), Vec3::NEG_Z.extend(0.0)),
  ];
  let Some(answers) = run_gpu_probe(
    "common/local_lights",
    "let right: vec3<f32> = vec3<f32>(1.0, 0.0, 0.0);
  let up: vec3<f32> = vec3<f32>(0.0, 1.0, 0.0);
  let point: vec3<f32> = first.xyz;
  let along: vec3<f32> = cross(second.xyz, vec3<f32>(0.6, 0.0, 0.8));
  let other: vec3<f32> = point + 0.3 * along + 0.2 * cross(second.xyz, along);
  let apart: vec2<f32> = face_uv(other.xy, other.z, POINT_SCALE) - face_uv(point.xy, point.z, POINT_SCALE);
  answer = vec3<f32>(dot(plane_slope(point, second.xyz, right, up, POINT_SCALE), apart), 1.0 / other.z - 1.0 / point.z, 0.0);",
    &cases,
  ) else {
    return;
  };

  for ((point, plane), answer) in cases.iter().zip(answers) {
    assert!(
      (answer.x - answer.y).abs() < 1e-4,
      "{point} on {plane}: {} not {}",
      answer.x,
      answer.y
    );
  }
}

// The stored depth is steep near a light, so a rule by its differences would widen the first case to the full.
#[test]
fn a_penumbra_widens_by_the_casters_distance_from_the_point() {
  // The caster's and the point's distance, the bulb's radius and a texel's width, all in metres, then the texels.
  let cases: [(Vec4, f32); 5] = [
    (Vec4::new(0.48, 0.5, 0.05, 0.004), 1.0),
    (Vec4::new(0.4, 0.5, 0.05, 0.004), 3.125),
    (Vec4::new(4.0, 5.0, 0.05, 0.004), 3.125),
    (Vec4::new(4.0, 5.0, 0.025, 0.004), 1.5625),
    (Vec4::new(2.0, 5.0, 0.05, 0.004), 5.0),
  ];
  let Some(answers) = run_gpu_probe(
    "common/local_lights",
    "var place: ShadowPlace;
  place.near = 0.1;
  place.far = 20.0;
  place.distance = first.y;
  place.bulb = first.z;
  place.texel = first.w;
  let blocker: f32 = place.far * (first.x - place.near) / (first.x * (place.far - place.near));
  answer = vec3<f32>(penumbra_radius(place, blocker));",
    &cases.map(|(case, _)| (case, Vec4::ZERO)),
  ) else {
    return;
  };

  for ((case, texels), answer) in cases.iter().zip(answers) {
    assert!((answer.x - texels).abs() < 1e-2, "{case}: {} not {texels}", answer.x);
  }
}
