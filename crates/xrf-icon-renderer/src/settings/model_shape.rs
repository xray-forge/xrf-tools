use std::sync::Arc;

use xrf_math::{Aabb, Vector3d};
use xrf_ogf::OgfHeaderChunk;
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::settings::{ModelAxis, ModelRest};

/// How large a model is along each of its axes, which is all of its shape an icon's view asks: how it rests, and which
/// way it is long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelShape {
  /// Its extent along each axis of its own space, in metres.
  pub size: Vector3d,
}

impl Default for ModelShape {
  /// A model of no size, as one with no bounds to read is taken to be.
  fn default() -> Self {
    Self {
      size: Vector3d::new(0.0, 0.0, 0.0),
    }
  }
}

impl ModelShape {
  /// The least share of its longer side a standing model is high. A suit folded on its back stays under two thirds and
  /// a helmet on its back under a half; a helmet standing is over three quarters, and a figure higher than it is wide.
  const STANDING_HEIGHT: f32 = 0.7;
  /// How many times its next side a long model's longest is: a gun is 3.6 to 4.2, a guitar 2.6 and a torch with its
  /// light cone 2.2.
  const LONG: f32 = 2.5;

  /// The shape of a model filling `bounds`.
  pub fn of_bounds(bounds: &Aabb) -> Self {
    Self {
      size: &bounds.max - &bounds.min,
    }
  }

  /// The shape of the model `search` finds at `path`, by the bounds its header gives; none at all where there is none
  /// to read, which drawing it then reports.
  pub fn find(path: &XrayLogicalPath, search: &XraySearch) -> Self {
    let header: Option<Arc<OgfHeaderChunk>> = search
      .find(path.as_str())
      .ok()
      .flatten()
      .and_then(|asset| search.read_parsed(&asset, OgfHeaderChunk::read_from_bytes).ok());

    header
      .map(|header| Self::of_bounds(&header.bounding_box))
      .unwrap_or_default()
  }

  /// How it rests: standing where it is nearly as high as it is long.
  pub fn get_rest(&self) -> ModelRest {
    let Vector3d { x, y, z } = self.size;

    // A model with no bounds to read lies, as one whose height is nothing does.
    if y > 0.0 && y >= x.max(z) * Self::STANDING_HEIGHT {
      ModelRest::Standing
    } else {
      ModelRest::Lying
    }
  }

  /// The axis it is long along, where its longest side is [`Self::LONG`] times its next.
  pub fn find_long_axis(&self) -> Option<ModelAxis> {
    let [_, middle, long] = self.list_by_size();
    let middle: f32 = self.get_size(middle);

    (middle > 0.0 && self.get_size(long) >= middle * Self::LONG).then_some(long)
  }

  /// The axis it is thinnest along.
  pub fn get_thin_axis(&self) -> ModelAxis {
    self.list_by_size()[0]
  }

  /// How large it is along `axis`.
  pub fn get_size(&self, axis: ModelAxis) -> f32 {
    match axis {
      ModelAxis::X => self.size.x,
      ModelAxis::Y => self.size.y,
      ModelAxis::Z => self.size.z,
    }
  }

  /// Its axes, the shortest first.
  fn list_by_size(&self) -> [ModelAxis; 3] {
    let mut axes: [ModelAxis; 3] = [ModelAxis::X, ModelAxis::Y, ModelAxis::Z];

    axes.sort_by(|left, right| self.get_size(*left).total_cmp(&self.get_size(*right)));
    axes
  }
}
