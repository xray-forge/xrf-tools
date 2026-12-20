use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_job::parallel;
use xrf_ltx::Ltx;
use xrf_vfs::XraySearch;

use crate::level::recorded_read::RecordedRead;
use crate::level::{LevelConfigs, LevelSource};
use crate::parts::{
  LevelCollisionForm, LevelSectionsPart, LevelSpawn, LevelSpawnPart, LevelStartPart, ResolvedConfigs,
};

/// What an open reads of what stands in the level: its spawn and its collision form, then its start places over both,
/// beside the game's configs. Each failure is its part's to keep.
pub(crate) struct SpawnedReads {
  pub spawn: RecordedRead<XrfResult<Arc<LevelSpawn>>>,
  /// The collision form, read once here for the start and kept for the parts derived from it.
  pub form: RecordedRead<XrfResult<Arc<LevelCollisionForm>>>,
  /// Whether each place the level may open at is under the open sky; none without a spawn.
  pub open: RecordedRead<Vec<bool>>,
  /// The sections the spawn names; none without a spawn to name them.
  pub sections: Option<RecordedRead<XrfResult<Arc<Ltx>>>>,
}

impl SpawnedReads {
  /// Reads `source` through `search`. The configs are the longest read of an open, and the renderer's first texture
  /// needs them, so they start beside the spawn rather than after it.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch, configs: &LevelConfigs) -> Self {
    let ((spawn, form), resolved) = parallel::join(
      || {
        parallel::join(
          || -> RecordedRead<XrfResult<Arc<LevelSpawn>>> {
            xrf_profiler::scope!("level spawn");

            RecordedRead::of(search, |search| LevelSpawnPart::read(source, search, configs))
          },
          || -> RecordedRead<XrfResult<Arc<LevelCollisionForm>>> {
            xrf_profiler::scope!("level collision form");

            RecordedRead::of(search, |search| LevelCollisionForm::read(source, search).map(Arc::new))
          },
        )
      },
      || -> RecordedRead<XrfResult<ResolvedConfigs>> {
        xrf_profiler::scope!("level configs");

        RecordedRead::of(search, |search| LevelSectionsPart::resolve(source, search, configs))
      },
    );

    // The start is found over the spawn and the form, so the inputs of both invalidate it.
    let open: RecordedRead<Vec<bool>> = RecordedRead::over(&spawn, search, |_| {
      spawn.value.as_deref().map_or_else(
        |_| Vec::new(),
        |found| {
          xrf_profiler::scope!("level start");

          LevelStartPart::find_open(source, &form.value, found)
        },
      )
    });

    open.inputs.extend_from(&form.inputs);
    // The sections kept are those the spawn names.
    resolved.inputs.extend_from(&spawn.inputs);

    let sections: Option<RecordedRead<XrfResult<Arc<Ltx>>>> = match spawn.value.as_deref() {
      Ok(found) => Some(RecordedRead {
        value: resolved
          .value
          .map(|resolved| LevelSectionsPart::keep(source, &resolved, found)),
        inputs: resolved.inputs,
      }),
      Err(_) => None,
    };

    Self {
      spawn,
      form,
      open,
      sections,
    }
  }
}
