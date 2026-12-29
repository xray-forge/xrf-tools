use xrf_game_definition::Definition;

use crate::definition::volume_shape_definition::VolumeShapeDefinition;
use crate::part::volume_part::VolumePart;

/// Space that an object takes and nobody is stopped by, such as a quest zone.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct VolumeDefinition {
  /// Shapes that make it up; what is inside any of them is inside the volume.
  pub shapes: Vec<VolumeShapeDefinition>,
}

impl VolumeDefinition {
  /// Creates the part of a placement, of the shapes that are either a ball or a box.
  pub fn create_part(&self) -> VolumePart {
    VolumePart {
      shapes: self
        .shapes
        .iter()
        .filter_map(VolumeShapeDefinition::create_shape)
        .collect(),
    }
  }
}
