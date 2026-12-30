use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind};
use xrf_math::glam::Vec3;
use xrf_math::{Cylinder, Obb, Sphere, Vector3d};
use xrf_model_definition::HitShapeKind;

use crate::hit_shape::hit_shape::HitShape;

fn shape(kind: SkeletonBoneShapeKind) -> SkeletonBoneShape {
  SkeletonBoneShape {
    kind,
    ..OgfSkeletonFixture::render_bind(Vector3d::ZERO, Vector3d::ZERO).shape
  }
}

/// Returns the points of a shape in X-Ray's space of its bone, whose X is the other way.
fn list_points(shape: &HitShape) -> Vec<Vec3> {
  shape
    .mesh
    .positions
    .iter()
    .map(|it| (shape.rotation * Vec3::from(*it) + shape.translation) * Vec3::new(-1.0, 1.0, 1.0))
    .collect()
}

#[test]
fn places_a_box_by_its_corners_even_when_its_axes_are_mirrored() {
  let (sin, cos): (f32, f32) = 0.5_f32.sin_cos();
  let axes: [Vec3; 3] = [
    Vec3::new(cos, sin, 0.0),
    Vec3::new(-sin, cos, 0.0),
    Vec3::new(0.0, 0.0, 1.0),
  ];
  let center: Vec3 = Vec3::new(1.0, 2.0, 3.0);
  let half: Vec3 = Vec3::new(0.1, 0.2, 0.3);

  for mirror in [1.0, -1.0] {
    let axes: [Vec3; 3] = [axes[0], axes[1], axes[2] * mirror];
    let read: HitShape = HitShape::read(&SkeletonBoneShape {
      obb: Obb {
        rotation: axes.map(Vector3d::from),
        center: Vector3d::from(center),
        half_extents: Vector3d::from(half),
      },
      ..shape(SkeletonBoneShapeKind::Box)
    })
    .expect("expect a box");
    let points: Vec<Vec3> = list_points(&read);

    assert_eq!(read.kind, HitShapeKind::Box);
    assert!(read.rotation.is_normalized());

    for corner in 0..8_u8 {
      let expected: Vec3 = (0..3).fold(center, |at, axis| {
        at + axes[axis] * half[axis] * if (corner >> axis) & 1 == 0 { 1.0 } else { -1.0 }
      });

      assert!(
        points.iter().any(|it| it.abs_diff_eq(expected, 1e-6)),
        "expect a corner at {expected}, got {points:?}"
      );
    }
  }
}

#[test]
fn places_a_sphere_and_a_cylinder_as_x_ray_describes_them() {
  let sphere: HitShape = HitShape::read(&SkeletonBoneShape {
    sphere: Sphere {
      center: Vector3d::new(1.0, 2.0, 3.0),
      radius: 0.5,
    },
    ..shape(SkeletonBoneShapeKind::Sphere)
  })
  .expect("expect a sphere");
  let axis: Vec3 = Vec3::new(1.0, 2.0, -2.0) / 3.0;
  let cylinder: HitShape = HitShape::read(&SkeletonBoneShape {
    cylinder: Cylinder {
      center: Vector3d::new(1.0, 2.0, 3.0),
      direction: Vector3d::from(axis),
      height: 2.0,
      radius: 0.25,
    },
    ..shape(SkeletonBoneShapeKind::Cylinder)
  })
  .expect("expect a cylinder");

  assert_eq!(
    (sphere.kind, cylinder.kind),
    (HitShapeKind::Sphere, HitShapeKind::Cylinder)
  );

  for point in list_points(&sphere) {
    assert!((point.distance(Vec3::new(1.0, 2.0, 3.0)) - 0.5).abs() < 1e-6);
  }

  for point in list_points(&cylinder) {
    let from: Vec3 = point - Vec3::new(1.0, 2.0, 3.0);
    let along: f32 = from.dot(axis);

    assert!((along.abs() - 1.0).abs() < 1e-6, "{along}");
    assert!(((from - axis * along).length() - 0.25).abs() < 1e-6);
  }
}

#[test]
fn reads_no_shape_from_a_kind_the_engine_does_not_know_or_from_numbers_that_describe_none() {
  // The fixture's box has no axes, and its other shapes no size.
  for kind in [
    SkeletonBoneShapeKind::None,
    SkeletonBoneShapeKind::Unknown(62),
    SkeletonBoneShapeKind::Box,
    SkeletonBoneShapeKind::Sphere,
    SkeletonBoneShapeKind::Cylinder,
  ] {
    assert!(HitShape::read(&shape(kind)).is_none(), "{kind:?}");
  }

  assert!(
    HitShape::read(&SkeletonBoneShape {
      sphere: Sphere {
        center: Vector3d::new(f32::NAN, 0.0, 0.0),
        radius: 1.0,
      },
      ..shape(SkeletonBoneShapeKind::Sphere)
    })
    .is_none()
  );
}

#[test]
fn keeps_the_tilt_of_a_cylinder_almost_along_its_own_axis() {
  for axis in [Vec3::new(6e-4, 1.0, 0.0), Vec3::new(6e-4, -1.0, 0.0), Vec3::NEG_Y] {
    let read: HitShape = HitShape::read(&SkeletonBoneShape {
      cylinder: Cylinder {
        center: Vector3d::ZERO,
        direction: Vector3d::from(axis),
        height: 2.0,
        radius: 0.25,
      },
      ..shape(SkeletonBoneShapeKind::Cylinder)
    })
    .expect("expect a cylinder");
    let written: Vec3 = read.rotation * Vec3::Y * Vec3::new(-1.0, 1.0, 1.0);

    assert!(
      written.abs_diff_eq(axis.normalize(), 1e-6),
      "expect {axis}, got {written}"
    );
  }
}

#[test]
fn takes_a_flat_box_and_one_a_thousandth_too_long_but_no_skewed_or_negative_one() {
  let read = |scale: f32, skew: f32, half: Vec3| {
    HitShape::read(&SkeletonBoneShape {
      obb: Obb {
        rotation: [Vec3::X * scale, Vec3::new(skew, 1.0, 0.0), Vec3::Z].map(Vector3d::from),
        center: Vector3d::ZERO,
        half_extents: Vector3d::from(half),
      },
      ..shape(SkeletonBoneShapeKind::Box)
    })
    .is_some()
  };
  let half: Vec3 = Vec3::new(0.1, 0.2, 0.3);

  assert!(read(1.0, 0.0, half));
  assert!(read(1.0, 0.0, Vec3::new(0.1, 0.0, 0.3)));
  assert!(read(1.001, 0.0, half));
  assert!(!read(1.01, 0.0, half));
  assert!(!read(1.0, 0.01, half));
  assert!(!read(1.0, 0.0, Vec3::new(0.1, -0.2, 0.3)));
}
