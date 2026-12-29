use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::Vec3;

use crate::level::level_volume::LevelVolume;
use crate::shape::volume_shape::VolumeShape;

/// Volumes of one level, in a grid seen from above, so that finding those at a point tests only the ones near it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LevelVolumes {
  volumes: Arc<[LevelVolume]>,
  /// Indexes of the volumes that may reach into each cell.
  cells: HashMap<(i32, i32), Vec<usize>>,
  /// Indexes of the volumes of too many cells to list, tested at every point.
  wide: Vec<usize>,
}

impl LevelVolumes {
  /// Side of a cell in metres: most volumes are rooms and yards, which take a few cells.
  const CELL: f32 = 16.0;

  /// Most cells to list a volume in: a square of 1 km. One spawn entry with an absurd size must not fill the memory.
  const MOST_CELLS: i64 = 64 * 64;

  pub(crate) fn new(volumes: Vec<LevelVolume>) -> Self {
    let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut wide: Vec<usize> = Vec::new();

    for (index, volume) in volumes.iter().enumerate() {
      if volume.shapes.iter().any(Self::is_wide) {
        wide.push(index);

        continue;
      }

      for shape in &volume.shapes {
        let (low, high): (Vec3, Vec3) = shape.get_bounds();
        let ((from_x, from_z), (to_x, to_z)) = (Self::find_cell(low), Self::find_cell(high));

        for x in from_x..=to_x {
          for z in from_z..=to_z {
            let found: &mut Vec<usize> = cells.entry((x, z)).or_default();

            // Two shapes of one volume may share a cell.
            if found.last() != Some(&index) {
              found.push(index);
            }
          }
        }
      }
    }

    Self {
      volumes: volumes.into(),
      cells,
      wide,
    }
  }

  /// Returns every volume, each at its index.
  pub(crate) fn get_volumes(&self) -> &Arc<[LevelVolume]> {
    &self.volumes
  }

  /// Returns the indexes of the volumes that `point` is inside of, each once.
  pub(crate) fn list_at(&self, point: Vec3) -> impl Iterator<Item = usize> {
    self
      .cells
      .get(&Self::find_cell(point))
      .into_iter()
      .flatten()
      .chain(&self.wide)
      .copied()
      .filter(move |index| self.volumes[*index].contains(point))
  }

  /// Returns whether `shape` reaches over more than [`Self::MOST_CELLS`].
  fn is_wide(shape: &VolumeShape) -> bool {
    let (low, high): (Vec3, Vec3) = shape.get_bounds();
    let ((from_x, from_z), (to_x, to_z)) = (Self::find_cell(low), Self::find_cell(high));
    let count = |from: i32, to: i32| i64::from(to) - i64::from(from) + 1;

    count(from_x, to_x).saturating_mul(count(from_z, to_z)) > Self::MOST_CELLS
  }

  /// Returns the cell of `point`; one out of every number's range is in the outermost.
  fn find_cell(point: Vec3) -> (i32, i32) {
    let index = |place: f32| (place / Self::CELL).floor() as i32;

    (index(point.x), index(point.z))
  }
}
