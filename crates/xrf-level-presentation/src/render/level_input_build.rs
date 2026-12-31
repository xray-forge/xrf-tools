use xrf_level_source::{
  LevelCollisionFormPart, LevelCollisionPart, LevelEnvironmentPart, LevelGeometryPart, LevelGraphPart,
  LevelPlacementsPart, LevelSectionsPart, LevelSpawnPart, SelectedLevel,
};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::parts::LevelHemiPart;
use crate::sound::LevelSoundFilesPart;

/// Build of a pooled level part, run ahead of the loads that read it so none waits for it inside the pool.
#[derive(Clone, Copy)]
pub(crate) struct LevelInputBuild {
  pub(crate) part: SessionPartId,
  pub(crate) build: fn(&SessionSnapshot<SelectedLevel>, &XraySearch),
}

impl LevelInputBuild {
  /// Builds of every pooled part the level reads reach, each through the part's own `get`.
  ///
  /// A failure is left to the loads, which read the part again. A test fails when a pooled part is missing here.
  const ALL: [Self; 10] = [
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
    Self::of::<LevelSoundFilesPart>(|level, search| {
      let _ = LevelSoundFilesPart::get(level, search);
    }),
  ];

  const fn of<K: SessionPart>(build: fn(&SessionSnapshot<SelectedLevel>, &XraySearch)) -> Self {
    Self {
      part: SessionPartId::of::<K>(),
      build,
    }
  }

  /// Returns the build of `part`, or `None` for a part that is not pooled.
  pub(crate) fn find(part: SessionPartId) -> Option<Self> {
    Self::ALL.into_iter().find(|build| build.part == part)
  }

  /// Lists the builds a read of `parts` waits for, each once.
  ///
  /// A part that is not pooled is built by its reader, so the builds of its dependencies are listed instead.
  pub(crate) fn list_for(parts: &[SessionPartId]) -> Vec<Self> {
    let mut builds: Vec<Self> = Vec::new();
    let mut pending: Vec<SessionPartId> = parts.iter().rev().copied().collect();

    while let Some(part) = pending.pop() {
      if !part.is_pooled() {
        pending.extend(part.get_dependencies().iter().rev());
      } else if let Some(build) = Self::find(part)
        && !builds.iter().any(|listed| listed.part == part)
      {
        builds.push(build);
      }
    }

    builds
  }
}
