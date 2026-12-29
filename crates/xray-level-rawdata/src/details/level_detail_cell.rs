use xray_level::DetailModel;
use xrf_math::Vector2d;

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::details::level_detail_cell_span::LevelDetailCellSpan;

/// Rectangle of whole pixels in a detail atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LevelDetailCell {
  pub(crate) x: LevelDetailCellSpan,
  pub(crate) y: LevelDetailCellSpan,
}

impl LevelDetailCell {
  /// Returns the smallest cell of a `width` by `height` atlas that holds the coordinates of `model`, each side a power of
  /// two pixels at a multiple of its length, or `None` for a model without vertices.
  ///
  /// Textures mostly have such sizes and stand at such places, so the cell seldom takes in a neighbour, except for a
  /// model that reaches outside its texture.
  pub(crate) fn around(model: &DetailModel, (width, height): (u32, u32)) -> Option<Self> {
    Some(Self {
      x: LevelDetailCellSpan::around(model.vertices.iter().map(|vertex| vertex.u), width)?,
      y: LevelDetailCellSpan::around(model.vertices.iter().map(|vertex| vertex.v), height)?,
    })
  }

  /// Merges the cells that overlap, so no pixel is in two.
  pub(crate) fn merge(cells: impl IntoIterator<Item = Self>) -> Vec<Self> {
    let mut merged: Vec<Self> = Vec::new();

    for mut cell in cells {
      // A grown cell can reach another, so each merge looks again.
      while let Some(index) = merged.iter().position(|held| held.overlaps(&cell)) {
        cell = cell.join(&merged.swap_remove(index));
      }

      merged.push(cell);
    }

    merged
  }

  /// Returns whether `other` lies inside this cell.
  pub(crate) fn holds(&self, other: &Self) -> bool {
    self.x.holds(&other.x) && self.y.holds(&other.y)
  }

  /// Returns the cell's place in its atlas of `width` by `height`.
  pub(crate) fn get_place(&self, (width, height): (u32, u32)) -> LevelBuildAtlasPlace {
    LevelBuildAtlasPlace {
      offset: Vector2d::new(self.x.start as f32 / width as f32, self.y.start as f32 / height as f32),
      scale: Vector2d::new(
        self.x.length as f32 / width as f32,
        self.y.length as f32 / height as f32,
      ),
      is_rotated: false,
    }
  }

  fn overlaps(&self, other: &Self) -> bool {
    self.x.overlaps(&other.x) && self.y.overlaps(&other.y)
  }

  fn join(&self, other: &Self) -> Self {
    Self {
      x: self.x.join(&other.x),
      y: self.y.join(&other.y),
    }
  }
}
