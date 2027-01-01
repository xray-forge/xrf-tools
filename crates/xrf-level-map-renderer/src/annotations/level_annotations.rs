use xrf_error::XrfResult;
use xrf_level_presentation::{LevelObjectKind, LevelObjectsDescription};
use xrf_level_source::{LevelGraphPart, LevelPlacementsPart, SelectedLevel, UnreadableLevelFile};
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
  /// Companion files of the level that do not read, so their objects are not among these.
  pub(crate) unreadable: Vec<UnreadableLevelFile>,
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

    let described: LevelObjectsDescription = LevelObjectsDescription::read(current, search)?;

    Ok(Self {
      unreadable: LevelPlacementsPart::get(current, search).unreadable.clone(),
      ..Self::of(&described)
    })
  }

  /// Lists the files that do not read, of those that hold objects of `kinds`.
  pub fn list_unreadable(&self, kinds: &[LevelObjectKind]) -> Vec<UnreadableLevelFile> {
    self
      .unreadable
      .iter()
      .filter(|file| {
        kinds
          .iter()
          .filter_map(|kind| kind.get_placement_file())
          .any(|holder| holder.get_name() == file.name)
      })
      .cloned()
      .collect()
  }

  /// Creates the annotations of `objects`.
  pub(crate) fn of(objects: &LevelObjectsDescription) -> Self {
    Self {
      volumes: objects.objects.iter().filter_map(AnnotationVolume::of).collect(),
      patrols: objects.objects.iter().filter_map(AnnotationPatrol::of).collect(),
      markers: objects.objects.iter().filter_map(AnnotationMarker::of).collect(),
      unreadable: Vec::new(),
    }
  }
}
