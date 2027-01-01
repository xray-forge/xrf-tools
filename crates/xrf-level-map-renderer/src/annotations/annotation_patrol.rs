use xrf_level_presentation::{LevelObject, LevelObjectPatrol};

use crate::annotations::{AnnotationLink, AnnotationOutline, AnnotationPoint};

/// Patrol path from above: its points, and the links between them by index.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AnnotationPatrol {
  pub name: String,
  pub points: Vec<AnnotationPoint>,
  pub links: Vec<AnnotationLink>,
}

impl AnnotationPatrol {
  /// Returns `object`'s path from above, or `None` when it is not a patrol path.
  pub(crate) fn of(object: &LevelObject) -> Option<Self> {
    let patrol: &LevelObjectPatrol = object.patrol.as_ref()?;

    Some(Self {
      name: object.name.clone(),
      points: patrol
        .points
        .iter()
        .map(AnnotationOutline::from_renderer_point)
        .collect(),
      links: patrol
        .links
        .iter()
        .map(|link| AnnotationLink {
          from: link.from as usize,
          to: link.to as usize,
        })
        .collect(),
    })
  }
}
