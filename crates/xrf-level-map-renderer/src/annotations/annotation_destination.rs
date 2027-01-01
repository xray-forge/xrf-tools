use xrf_level_presentation::LevelObjectDestination;

use crate::annotations::{AnnotationOutline, AnnotationPoint};

/// Level that a level changer leads to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AnnotationDestination {
  pub level: String,
  /// Unit direction toward it, in engine `x` and `z`; `None` when it is not known.
  pub direction: Option<AnnotationPoint>,
}

impl From<&LevelObjectDestination> for AnnotationDestination {
  fn from(destination: &LevelObjectDestination) -> Self {
    Self {
      level: destination.level.clone(),
      direction: destination
        .direction
        .as_ref()
        .map(AnnotationOutline::from_renderer_point),
    }
  }
}
