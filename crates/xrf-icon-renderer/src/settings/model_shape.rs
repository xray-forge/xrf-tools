use xrf_math::{Aabb, Vector3d};
use xrf_vfs::{XrayAssetType, XrayLogicalPath};

use crate::scene::ModelFiles;
use crate::settings::{ModelAxis, ModelRest};

/// Size of a model along each axis, from which an icon's view takes its resting position and long axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelShape {
  /// Extent along each axis in engine space, in metres.
  pub size: Vector3d,
}

impl Default for ModelShape {
  /// Returns a shape of zero size, used for a model whose bounds cannot be read.
  fn default() -> Self {
    Self {
      size: Vector3d::new(0.0, 0.0, 0.0),
    }
  }
}

impl ModelShape {
  /// Least height of a standing model, as a share of its longer horizontal side.
  ///
  /// A suit folded on its back stays under two thirds and a helmet on its back under a half, while a standing helmet is
  /// over three quarters and a figure is taller than it is wide.
  const STANDING_HEIGHT: f32 = 0.7;
  /// Least ratio of a long model's longest side to its next: a gun has 3.6 to 4.2, a guitar 2.6, and a torch with its
  /// light cone 2.2.
  const LONG: f32 = 2.5;

  /// Creates the shape of a model with these bounds.
  pub fn of_bounds(bounds: &Aabb) -> Self {
    Self {
      size: &bounds.max - &bounds.min,
    }
  }

  /// Reads the shape of the model that the game draws for the visual at `path`, from the bounds in the header of an
  /// `.ogf` or around the vertices of a glTF model.
  ///
  /// Returns a zero size when they do not read, because drawing the model reports the error.
  pub fn find(path: &XrayLogicalPath, files: &ModelFiles) -> Self {
    XrayAssetType::Ogf
      .get_rules()
      .and_then(|rules| rules.to_reference(path))
      .and_then(|name| files.get_visuals().read_bind_pose_bounds(&name).ok())
      .map(|bounds| Self::of_bounds(&bounds))
      .unwrap_or_default()
  }

  /// Returns the resting position, standing when the model's height is at least `STANDING_HEIGHT` of its longer
  /// horizontal side.
  pub fn get_rest(&self) -> ModelRest {
    let Vector3d { x, y, z } = self.size;

    // A model without bounds, or without height, counts as lying.
    if y > 0.0 && y >= x.max(z) * Self::STANDING_HEIGHT {
      ModelRest::Standing
    } else {
      ModelRest::Lying
    }
  }

  /// Finds the long axis, when the longest side is at least `LONG` times the next.
  pub fn find_long_axis(&self) -> Option<ModelAxis> {
    let [_, middle, long] = self.list_by_size();
    let middle: f32 = self.get_size(middle);

    (middle > 0.0 && self.get_size(long) >= middle * Self::LONG).then_some(long)
  }

  /// Returns the axis of the shortest side.
  pub fn get_thin_axis(&self) -> ModelAxis {
    self.list_by_size()[0]
  }

  /// Returns the size along `axis`.
  pub fn get_size(&self, axis: ModelAxis) -> f32 {
    match axis {
      ModelAxis::X => self.size.x,
      ModelAxis::Y => self.size.y,
      ModelAxis::Z => self.size.z,
    }
  }

  /// Returns the axes, shortest first.
  fn list_by_size(&self) -> [ModelAxis; 3] {
    let mut axes: [ModelAxis; 3] = [ModelAxis::X, ModelAxis::Y, ModelAxis::Z];

    axes.sort_by(|left, right| self.get_size(*left).total_cmp(&self.get_size(*right)));
    axes
  }
}
