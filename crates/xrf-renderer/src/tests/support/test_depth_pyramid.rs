use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::frame::targets::depth_pyramid::DepthPyramid;

/// A level of a depth pyramid, or the depth itself, row by row.
pub(crate) struct TestDepthLevel {
  pub size: (u32, u32),
  pub texels: Vec<f32>,
}

impl TestDepthLevel {
  pub(crate) fn get(&self, (x, y): (u32, u32)) -> f32 {
    self.texels[(y * self.size.0 + x) as usize]
  }
}

/// `reduction`'s pyramid of `depth`, reduced as a level-at-a-time reduction reads it: the first level over the depth
/// texels each texel covers, then each texel of a level over the two by two under it clamped to the level below, and for
/// the nearest over the third row or column the last takes where the level below is odd.
pub(crate) fn reduce_reference(
  depth: &TestDepthLevel,
  pyramid: &DepthPyramid,
  reduction: PyramidReduction,
) -> Vec<TestDepthLevel> {
  let is_nearest: bool = reduction == PyramidReduction::Nearest;
  let combine = |first: f32, second: f32| {
    if is_nearest {
      first.max(second)
    } else {
      first.min(second)
    }
  };
  let start: f32 = if is_nearest { 0.0 } else { 1.0 };
  let (depth_width, depth_height): (u32, u32) = depth.size;
  let mut levels: Vec<TestDepthLevel> = Vec::new();

  for level in 0..pyramid.levels {
    let size: (u32, u32) = pyramid.get_level_size(level);
    let texels: Vec<f32> = (0..size.1)
      .flat_map(|y| (0..size.0).map(move |x| (x, y)))
      .map(|(x, y)| match levels.last() {
        None => {
          let columns = (x * depth_width / size.0)..((x + 1) * depth_width).div_ceil(size.0).min(depth_width);
          let rows = (y * depth_height / size.1)..((y + 1) * depth_height).div_ceil(size.1).min(depth_height);

          rows
            .flat_map(|row| columns.clone().map(move |column| (column, row)))
            .fold(start, |reduced, at| combine(reduced, depth.get(at)))
        }
        Some(below) => {
          let (below_width, below_height): (u32, u32) = below.size;
          let extra = |at: u32, extent: u32, below_extent: u32| {
            u32::from(is_nearest && below_extent % 2 == 1 && at == extent - 1)
          };
          let (extra_x, extra_y): (u32, u32) = (extra(x, size.0, below_width), extra(y, size.1, below_height));

          (0..=1 + extra_y)
            .flat_map(|dy| (0..=1 + extra_x).map(move |dx| (dx, dy)))
            .map(|(dx, dy)| ((x * 2 + dx).min(below_width - 1), (y * 2 + dy).min(below_height - 1)))
            .fold(start, |reduced, at| combine(reduced, below.get(at)))
        }
      })
      .collect();

    levels.push(TestDepthLevel { size, texels });
  }

  levels
}
