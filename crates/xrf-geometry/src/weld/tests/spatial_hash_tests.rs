use xrf_math::{EPS_L, Vector3d};

use crate::weld::spatial_hash::SpatialHash;

fn find(hash: &SpatialHash, points: &[Vector3d], position: &Vector3d) -> Option<u32> {
  hash.find_first(position, |point| points[point as usize].similar(position, EPS_L))
}

#[test]
fn finds_the_point_a_scan_finds_first() {
  // Points packed closer than the reach, on both sides of cell borders and of zero.
  let points: Vec<Vector3d> = (0..4_000_u32)
    .map(|index| {
      let at = |factor: u32| ((index * factor) % 331) as f32 * EPS_L * 0.4 - EPS_L * 66.0;

      Vector3d::new(at(7), at(13) * 0.02, at(29) * 0.02)
    })
    .collect();
  let mut hash: SpatialHash = SpatialHash::new(EPS_L);

  for (count, position) in points.iter().enumerate() {
    assert_eq!(
      find(&hash, &points, position),
      points[..count]
        .iter()
        .position(|point| point.similar(position, EPS_L))
        .map(|index| index as u32),
      "point {count}"
    );
    hash.push(position);
  }
}

#[test]
fn forgets_the_points_taken_back() {
  let points: [Vector3d; 3] = [
    Vector3d::new(1.0, 2.0, 3.0),
    Vector3d::new(5.0, 2.0, 3.0),
    Vector3d::new(1.0, 2.0, 3.0),
  ];
  let mut hash: SpatialHash = SpatialHash::new(EPS_L);

  for point in &points {
    hash.push(point);
  }

  hash.truncate(1);

  assert_eq!(find(&hash, &points, &points[0]), Some(0));
  assert_eq!(find(&hash, &points, &points[1]), None);

  hash.truncate(0);

  assert_eq!(find(&hash, &points, &points[0]), None);
}
