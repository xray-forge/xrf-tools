use std::sync::Arc;

use xray_spawn::SpawnLevelGraph;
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
  /// Reads the open level's annotations, with the directions of its level changers from the level's graph.
  ///
  /// # Errors
  ///
  /// Returns an error when the level has no name, or its spawn or graph cannot be read.
  pub fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Self> {
    let graph: Arc<SpawnLevelGraph> = LevelGraphPart::get(current, search)?;

    Ok(Self::of(
      &LevelObjectsDescription::read(current, search)?,
      &graph,
      &current.source.require_name()?,
    ))
  }

  /// Creates the annotations of `objects` on the level named `level`; `graph` gives the directions of its level
  /// changers.
  pub(crate) fn of(objects: &LevelObjectsDescription, graph: &SpawnLevelGraph, level: &str) -> Self {
    Self {
      volumes: objects
        .objects
        .iter()
        .filter_map(|object| AnnotationVolume::of(object, graph, level))
        .collect(),
      patrols: objects.objects.iter().filter_map(AnnotationPatrol::of).collect(),
      markers: objects.objects.iter().filter_map(AnnotationMarker::of).collect(),
    }
  }
}
