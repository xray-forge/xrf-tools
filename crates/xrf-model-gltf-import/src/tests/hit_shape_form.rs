use xrf_math::glam::DVec3;
use xrf_model_definition::HitShapeKind;

use crate::skeleton::hit_shape_form::HitShapeForm;

#[test]
fn takes_round_shapes_with_few_points_by_their_farthest_one() {
  let golden: f64 = f64::midpoint(1.0, 5.0_f64.sqrt());
  let ball: Vec<DVec3> = [(1.0, golden), (1.0, -golden), (-1.0, golden), (-1.0, -golden)]
    .into_iter()
    .flat_map(|(a, b)| [DVec3::new(0.0, a, b), DVec3::new(a, b, 0.0), DVec3::new(b, 0.0, a)])
    .collect();
  let form: HitShapeForm = HitShapeForm::measure(HitShapeKind::Sphere, &ball);

  assert_eq!(form.check(&ball), Ok(()));
  assert!((form.radius - 1.0_f64.hypot(golden)).abs() < 1e-9);

  // Narrower across its flat sides than across its corners.
  let prism: Vec<DVec3> = (0..12)
    .map(|it| {
      let (sin, cos) = (f64::from(it) * std::f64::consts::FRAC_PI_3).sin_cos();

      DVec3::new(cos, if it < 6 { -2.0 } else { 2.0 }, sin)
    })
    .collect();
  let form: HitShapeForm = HitShapeForm::measure(HitShapeKind::Cylinder, &prism);

  assert_eq!(form.check(&prism), Ok(()));
  assert!((form.radius - 1.0).abs() < 1e-9);

  let squeezed: Vec<DVec3> = prism.iter().map(|it| *it * DVec3::new(1.5, 1.0, 1.0)).collect();

  assert!(
    HitShapeForm::measure(HitShapeKind::Cylinder, &squeezed)
      .check(&squeezed)
      .is_err()
  );
}

#[test]
fn takes_a_flat_box_and_no_flat_cylinder() {
  let sheet: [DVec3; 2] = [DVec3::new(1.0, 0.0, 1.0), DVec3::new(-1.0, 0.0, -1.0)];

  assert!(HitShapeForm::measure(HitShapeKind::Box, &sheet).has_size());
  assert!(!HitShapeForm::measure(HitShapeKind::Cylinder, &sheet).has_size());
}
