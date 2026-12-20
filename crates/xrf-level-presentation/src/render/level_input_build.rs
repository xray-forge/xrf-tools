use xrf_level_source::{
  LevelCollisionFormPart, LevelCollisionPart, LevelEnvironmentPart, LevelGeometryPart, LevelGraphPart,
  LevelPlacementsPart, LevelSectionsPart, LevelSpawnPart, SelectedLevel,
};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::parts::LevelHemiPart;

/// How a pooled level part is built as an input of the loads reading it, ahead of them, so none waits for its build
/// inside the pool.
#[derive(Clone, Copy)]
pub(crate) struct LevelInputBuild {
  pub(crate) part: SessionPartId,
  pub(crate) build: fn(&SessionSnapshot<SelectedLevel>, &XraySearch),
}

impl LevelInputBuild {
  /// Every pooled part a level's reads reach, each built as its own `get` builds it; a failure is left to the loads,
  /// which read it again.
  const ALL: [Self; 9] = [
    Self::of::<LevelGeometryPart>(|level, search| {
      let _ = LevelGeometryPart::get(level, search);
    }),
    Self::of::<LevelSpawnPart>(|level, search| {
      let _ = LevelSpawnPart::get(level, search);
    }),
    Self::of::<LevelSectionsPart>(|level, search| {
      let _ = LevelSectionsPart::get(level, search);
    }),
    Self::of::<LevelEnvironmentPart>(|level, search| {
      let _ = LevelEnvironmentPart::get(level, search);
    }),
    Self::of::<LevelCollisionFormPart>(|level, search| {
      let _ = LevelCollisionFormPart::get(level, search);
    }),
    Self::of::<LevelCollisionPart>(|level, search| {
      let _ = LevelCollisionPart::get(level, search);
    }),
    Self::of::<LevelHemiPart>(|level, search| {
      let _ = LevelHemiPart::get(level, search);
    }),
    Self::of::<LevelGraphPart>(|level, search| {
      let _ = LevelGraphPart::get(level, search);
    }),
    Self::of::<LevelPlacementsPart>(|level, search| {
      let _ = LevelPlacementsPart::get(level, search);
    }),
  ];

  const fn of<K: SessionPart>(build: fn(&SessionSnapshot<SelectedLevel>, &XraySearch)) -> Self {
    Self {
      part: SessionPartId::of::<K>(),
      build,
    }
  }

  /// The build of `part`, `None` for a part not pooled, which its reader builds itself.
  pub(crate) fn find(part: SessionPartId) -> Option<Self> {
    Self::ALL.into_iter().find(|build| build.part == part)
  }

  /// The builds a read of `parts` waits for, each once: a pooled part's own, and for a part not pooled, which its
  /// reader builds itself, those of the parts it reads. A pooled part's dependencies are its own build's inputs.
  pub(crate) fn list_for(parts: &[SessionPartId]) -> Vec<Self> {
    let mut builds: Vec<Self> = Vec::new();
    let mut pending: Vec<SessionPartId> = parts.iter().rev().copied().collect();

    while let Some(part) = pending.pop() {
      if !part.is_pooled() {
        pending.extend(part.get_dependencies().iter().rev());
      } else if let Some(build) = Self::find(part) {
        if !builds.iter().any(|listed| listed.part == part) {
          builds.push(build);
        }
      } else {
        debug_assert!(
          false,
          "The pooled part '{}' has no build ahead of its loads",
          part.get_name()
        );
      }
    }

    builds
  }
}
