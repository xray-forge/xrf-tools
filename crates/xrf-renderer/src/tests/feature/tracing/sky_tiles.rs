//! The budgeted trace's skip of a tile of the sky alone (`is_sky_tile`), held to the depth it stands for.

use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderTraceSize;

use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::tests::shader::gpu_probe::run_pyramid_gpu_probe;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_depth_pyramid::{TestDepthLevel, reduce_reference};

/// A depth of `size`, the sky's none but for a few texels, its last among them where `is_last_drawn`.
fn create_depth(size: (u32, u32), is_last_drawn: bool) -> TestDepthLevel {
  let mut texels: Vec<f32> = (0..size.0 * size.1)
    .map(|index| {
      let hash: u32 = (index ^ (index >> 7)).wrapping_mul(1_274_126_177);

      if (hash >> 16).is_multiple_of(1500) { 0.25 } else { 0.0 }
    })
    .collect();

  if let Some(last) = texels.last_mut() {
    *last = if is_last_drawn { 0.5 } else { 0.0 };
  }

  TestDepthLevel { size, texels }
}

/// A tile the trace skips holds no drawn texel, whatever the frame's size and the size it is traced at; and a tile with
/// none is skipped wherever its cell of the pyramid stands over it alone, short of the frame's far edges.
#[test]
fn a_skipped_tile_shows_the_sky_alone() {
  let Some(context) = create_test_context("to find the sky's tiles") else {
    return;
  };

  for size in [(256, 144), (197, 131), (333, 71), (64, 64), (20, 12), (5, 3), (1, 1)] {
    let pyramid: DepthPyramid = DepthPyramid::new_nearest(&context.device, size.0, size.1, DepthPyramid::RAY_LEVELS);

    for is_last_drawn in [false, true] {
      let depth: TestDepthLevel = create_depth(size, is_last_drawn);
      let levels: Vec<TestDepthLevel> = reduce_reference(&depth, &pyramid, PyramidReduction::Nearest);

      for trace_size in [RenderTraceSize::Half, RenderTraceSize::Full] {
        let side: u32 = ReflectionPass::BUDGET_TILE * trace_size.get_ratio();
        let tiles: Vec<(u32, u32)> = (0..size.1.div_ceil(side))
          .flat_map(|y| (0..size.0.div_ceil(side)).map(move |x| (x, y)))
          .collect();
        let cases: Vec<(Vec4, Vec4)> = tiles
          .iter()
          .map(|(x, y)| (Vec4::new(*x as f32, *y as f32, side as f32, 0.0), Vec4::ZERO))
          .collect();
        let Some(answers) = run_pyramid_gpu_probe(
          "common/reflection_trace",
          &levels,
          "answer.x = f32(is_sky_tile(probe_pyramid, vec2<u32>(first.xy), u32(first.z)));",
          &cases,
        ) else {
          return;
        };

        for ((x, y), answer) in tiles.iter().zip(answers) {
          let is_skipped: bool = answer.x > 0.5;
          let is_sky: bool = (y * side..((y + 1) * side).min(size.1))
            .all(|row| (x * side..((x + 1) * side).min(size.0)).all(|column| depth.get((column, row)) == 0.0));
          let is_alone: bool = x + 1 < size.0 / side && y + 1 < size.1 / side;

          assert!(
            is_sky || !is_skipped,
            "({x}, {y}) of {size:?} traced at {trace_size:?} is skipped over a drawn texel"
          );
          assert!(
            is_skipped || !is_sky || !is_alone,
            "({x}, {y}) of {size:?} traced at {trace_size:?} shows the sky and is not skipped"
          );
        }
      }
    }
  }
}
