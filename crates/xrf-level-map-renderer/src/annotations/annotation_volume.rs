use xrf_level_presentation::{LevelObject, LevelObjectKind, LevelObjectShape, LevelObjectVolume, LevelRestriction};

use crate::annotations::{AnnotationDestination, AnnotationOutline};

/// Level object with shapes, seen from above.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AnnotationVolume {
  pub kind: LevelObjectKind,
  pub name: String,
  pub outlines: Vec<AnnotationOutline>,
  /// Whether the volume keeps the actor inside, as an in-type restrictor does.
  pub is_in: bool,
  /// Where a level changer leads.
  pub destination: Option<AnnotationDestination>,
}

impl AnnotationVolume {
  /// Returns `object`'s footprint, or `None` for an object without shapes.
  pub(crate) fn of(object: &LevelObject) -> Option<Self> {
    let shapes: &[LevelObjectShape] = object.get_shapes()?;
    let volume: Option<&LevelObjectVolume> = object.volume.as_ref();

    Some(Self {
      kind: object.kind,
      name: object.name.clone(),
      outlines: shapes
        .iter()
        .map(|shape| AnnotationOutline::of(shape, &object.transform))
        .collect(),
      is_in: volume.is_some_and(|volume| volume.restriction == LevelRestriction::In),
      destination: volume
        .and_then(|volume| volume.destination.as_ref())
        .map(AnnotationDestination::from),
    })
  }
}
