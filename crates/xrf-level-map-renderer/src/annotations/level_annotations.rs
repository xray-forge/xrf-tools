use xrf_error::XrfResult;
use xrf_level_presentation::LevelObjectsDescription;
use xrf_level_source::{LevelGraphPart, SelectedLevel};
use xrf_session::SessionSnapshot;
use xrf_vfs::XraySearch;

use crate::annotations::{AnnotationMarker, AnnotationPatrol, AnnotationVolume};

/// Level objects as map annotations, in engine space from above: volumes by outline, patrol paths by their links, and
/// point objects by a dot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelAnnotations {
  pub(crate) volumes: Vec<AnnotationVolume>,
  pub(crate) patrols: Vec<AnnotationPatrol>,
  pub(crate) markers: Vec<AnnotationMarker>,
}

impl LevelAnnotations {
  /// Reads the open level's annotations.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn or the graph cannot be read, or the level has no name to find its graph by.
  pub fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Self> {
    // The objects are described without an unreadable graph, and a map would silently lack all that comes from it.
    LevelGraphPart::get(current, search)?;

    Ok(Self::of(&LevelObjectsDescription::read(current, search)?))
  }

  /// Creates the annotations of `objects`.
  pub(crate) fn of(objects: &LevelObjectsDescription) -> Self {
    Self {
      volumes: objects.objects.iter().filter_map(AnnotationVolume::of).collect(),
      patrols: objects.objects.iter().filter_map(AnnotationPatrol::of).collect(),
      markers: objects.objects.iter().filter_map(AnnotationMarker::of).collect(),
    }
  }
}
