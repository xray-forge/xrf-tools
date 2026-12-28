use serde::Serialize;
use xray_spawn::ClsId;
use xrf_level_source::LevelSpawnRelease;

/// Spawn data of a placed object: section, class, story id, release reason and visual.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectSpawn {
  pub section: String,
  pub clsid: ClsId,
  /// Story id; `None` for `INVALID_STORY_ID`.
  pub story_id: Option<u32>,
  /// Reason a new game releases it, if any; released objects are drawn only on request.
  pub release: Option<LevelSpawnRelease>,
  /// Visual index in the description; `None` when drawn as nothing.
  pub visual: Option<u32>,
}
