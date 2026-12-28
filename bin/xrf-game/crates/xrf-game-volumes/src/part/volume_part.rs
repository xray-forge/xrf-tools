use crate::part::volume_part_shape::VolumePartShape;

/// Part of a placement whose object has a volume: the space that any of its shapes takes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VolumePart {
  pub shapes: Vec<VolumePartShape>,
}
