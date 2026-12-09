use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_job::parallel;
use xrf_ltx::Ltx;
use xrf_vfs::XraySearch;

use crate::level::recorded_read::RecordedRead;
use crate::level::{LevelConfigs, LevelSource};
use crate::parts::{LevelSectionsPart, LevelSpawn, LevelSpawnPart, LevelStartPart, ResolvedConfigs};

/// What an open reads of what stands in the level: its spawn, then its start places, beside the game's configs. Each
/// failure is its part's to keep.
pub(crate) struct SpawnedReads {
  pub spawn: RecordedRead<XrfResult<Arc<LevelSpawn>>>,
  /// Whether each place the level may open at is under the open sky; none without a spawn.
  pub open: RecordedRead<Vec<bool>>,
  /// The sections the spawn names; none without a spawn to name them.
  pub sections: Option<RecordedRead<XrfResult<Arc<Ltx>>>>,
}

impl SpawnedReads {
  /// Reads `source` through `search`. The configs are the longest read of an open, and the renderer's first texture
  /// needs them, so they start beside the spawn rather than after it.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch, configs: &LevelConfigs) -> Self {
    let ((spawn, open), resolved) = parallel::join(
      || {
        let spawn: RecordedRead<XrfResult<Arc<LevelSpawn>>> = {
          xrf_profiler::scope!("level spawn");

          RecordedRead::of(search, |search| LevelSpawnPart::read(source, search, configs))
        };
        // The start is found over the spawn, so its inputs invalidate it too.
        let open: RecordedRead<Vec<bool>> = RecordedRead::over(&spawn, search, |search| {
          spawn.value.as_deref().map_or_else(
            |_| Vec::new(),
            |spawn| {
              xrf_profiler::scope!("level start");

              LevelStartPart::find_open(source, search, spawn)
            },
          )
        });

        (spawn, open)
      },
      || -> RecordedRead<XrfResult<ResolvedConfigs>> {
        xrf_profiler::scope!("level configs");

        RecordedRead::of(search, |search| LevelSectionsPart::resolve(source, search, configs))
      },
    );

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

    Self { spawn, open, sections }
  }
}
