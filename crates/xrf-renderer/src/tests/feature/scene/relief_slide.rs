use xrf_math::glam::{Vec2, Vec3, Vec4};

use crate::tests::shader::wgsl_probe::run_wgsl_probe;

/// `RELIEF_GRAZING` of `common/relief`.
const GRAZING: f32 = 0.41;

/// Relief's point seen at the origin of a surface on the ground, by an eye that moved since the last frame.
#[derive(Clone, Copy, Debug)]
struct ReliefLook {
  eye: Vec3,
  previous_eye: Vec3,
  /// Metres the point lies below the drawn surface.
  displacement: f32,
}

impl ReliefLook {
  const fn new(eye: [f32; 3], previous_eye: [f32; 3], displacement: f32) -> Self {
    Self {
      eye: Vec3::from_array(eye),
      previous_eye: Vec3::from_array(previous_eye),
      displacement,
    }
  }

  /// Returns how far along the ground a march from `eye` moves per metre of depth, where it meets the surface at `at`.
  fn get_slope(eye: Vec3, at: Vec2) -> Vec2 {
    let to_eye: Vec3 = (eye - Vec3::new(at.x, 0.0, at.y)).normalize();

    -Vec2::new(to_eye.x, to_eye.z) / (to_eye.y.abs() + GRAZING)
  }

  /// Returns the place on the surface where the last frame's march showed the point this frame's shows at the origin.
  fn get_previous_place(&self) -> Vec2 {
    let point: Vec2 = Self::get_slope(self.eye, Vec2::ZERO) * self.displacement;

    (0..32).fold(Vec2::ZERO, |place, _| {
      point - Self::get_slope(self.previous_eye, place) * self.displacement
    })
  }
}

fn slide(looks: &[ReliefLook]) -> Option<Vec<Vec4>> {
  let cases: Vec<(Vec4, Vec4)> = looks
    .iter()
    .map(|look| (look.eye.extend(look.displacement), look.previous_eye.extend(0.0)))
    .collect();

  run_wgsl_probe(
    "common/relief",
    "vec4<f32>(relief_slide(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 0.0), \
     normalize(probe.first.xyz), normalize(probe.second.xyz), probe.first.w), 0.0)",
    &cases,
  )
}

#[test]
fn slides_to_where_the_last_frame_showed_the_relief() {
  let looks: [ReliefLook; 7] = [
    // Sideways, over a hollow and over a bump.
    ReliefLook::new([0.0, 1.7, -2.0], [-0.05, 1.7, -2.0], 0.04),
    ReliefLook::new([0.0, 1.7, -2.0], [-0.05, 1.7, -2.0], -0.04),
    // Forward, from a steep look to a grazing one.
    ReliefLook::new([0.0, 1.7, -0.5], [0.0, 1.7, -0.55], 0.04),
    ReliefLook::new([0.0, 1.7, -1.7], [0.0, 1.7, -1.75], 0.04),
    ReliefLook::new([0.0, 1.7, -8.0], [0.0, 1.7, -8.1], 0.04),
    // Falling, and across at an angle.
    ReliefLook::new([0.3, 1.7, -2.0], [0.3, 1.8, -2.0], 0.04),
    ReliefLook::new([1.2, 0.9, -1.0], [1.15, 0.92, -1.05], 0.02),
  ];
  let Some(answered) = slide(&looks) else {
    return;
  };

  for (look, found) in looks.iter().zip(answered) {
    let expected: Vec2 = look.get_previous_place();

    assert!(expected.length() > 1e-5, "{look:?} does not move the relief");
    assert!(
      (Vec2::new(found.x, found.z) - expected).length() < expected.length() * 0.05,
      "{look:?}: {found} is not {expected}"
    );
    assert_eq!(found.y, 0.0, "{look:?} leaves the surface");
  }
}

#[test]
fn stays_in_place_under_a_still_eye() {
  let looks: [ReliefLook; 2] = [
    ReliefLook::new([0.4, 1.7, -2.0], [0.4, 1.7, -2.0], 0.04),
    ReliefLook::new([0.4, 0.2, -9.0], [0.4, 0.2, -9.0], -0.04),
  ];
  let Some(answered) = slide(&looks) else {
    return;
  };

  // A driver may round the two slopes apart, by far less than a thousandth of a pixel.
  for (look, found) in looks.iter().zip(answered) {
    assert!(found.length() < 1e-7, "{look:?}: {found}");
  }
}

#[test]
fn never_slides_a_point_on_the_drawn_surface() {
  let look: ReliefLook = ReliefLook::new([0.4, 1.7, -2.0], [0.1, 1.5, -2.2], 0.0);
  let Some(answered) = slide(&[look]) else {
    return;
  };

  assert_eq!(answered[0], Vec4::ZERO);
}
