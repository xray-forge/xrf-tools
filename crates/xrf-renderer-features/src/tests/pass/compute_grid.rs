use xrf_math::glam::Vec4;

use crate::pass::build::compute_grid::ComputeGrid;
use crate::tests::shader::wgsl_probe::run_wgsl_probe;

#[test]
fn keeps_a_dispatch_that_fits_on_one_row() {
  assert_eq!(ComputeGrid::with_limit(65_535).get_size(65_535), (65_535, 1));
  assert_eq!(ComputeGrid::with_limit(65_535).get_size(0), (0, 1));
}

#[test]
fn lays_a_dispatch_past_the_limit_over_rows_covering_every_workgroup() {
  let (x, y): (u32, u32) = ComputeGrid::with_limit(65_535).get_size(65_536);

  assert_eq!((x, y), (65_535, 2));
  assert!(u64::from(x) * u64::from(y) >= 65_536);
}

#[test]
fn reads_no_limit_below_one() {
  assert_eq!(ComputeGrid::with_limit(0).get_size(3), (1, 3));
}

#[test]
fn reads_back_every_row_of_an_indirect_dispatch() {
  // The count of workgroups, then the last invocation of a row of 64 each and its flat index.
  let cases: [(f32, [f32; 2], [f32; 3]); 4] = [
    (0.0, [0.0, 0.0], [0.0, 0.0, 0.0]),
    (65_535.0, [4_194_239.0, 0.0], [65_535.0, 1.0, 4_194_239.0]),
    (65_536.0, [0.0, 1.0], [65_535.0, 2.0, 4_194_240.0]),
    (131_071.0, [63.0, 2.0], [65_535.0, 3.0, 8_388_543.0]),
  ];
  let probes: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|(groups, [x, y], _)| (Vec4::new(*groups, 0.0, 0.0, 0.0), Vec4::new(*x, *y, 0.0, 0.0)))
    .collect();
  let Some(answers) = run_wgsl_probe(
    "common/compute_grid",
    "vec4<f32>(vec2<f32>(indirect_rows(u32(probe.first.x))),
      f32(indirect_index(vec3<u32>(probe.second.xyz), 64u)), 0.0)",
    &probes,
  ) else {
    return;
  };

  for ((groups, _, [columns, rows, index]), answer) in cases.iter().zip(answers) {
    assert_eq!(answer, Vec4::new(*columns, *rows, *index, 0.0), "{groups} workgroups");
  }
}
