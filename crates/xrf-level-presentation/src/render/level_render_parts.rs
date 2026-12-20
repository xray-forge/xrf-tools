use xrf_level_source::{LevelGeometryPart, LevelSurfacesPart};
use xrf_renderer_contract::{LevelPart, LevelParts};
use xrf_session::{SessionId, SessionPart, SessionPartId};
use xrf_world::WorldLevelRead;

use crate::render::LevelRenderSource;

/// Mapping from a level's session parts to its renderer scene: the shared scene, parts that restream it, and renderer
/// parts to reload.
pub struct LevelRenderParts;

impl LevelRenderParts {
  /// Parts whose staleness restreams the scene instead of reloading packages (`SessionChange::is_view_renewed`).
  /// Texture changes keep the scene; the texture watcher reloads them.
  pub const VIEW_PARTS: &'static [&'static str] = &[LevelGeometryPart::NAME, LevelSurfacesPart::NAME];

  /// Formats the key all sources of a session's level share their scene by.
  pub fn format_scene_key(session_id: SessionId) -> String {
    format!("level {session_id}")
  }

  /// Selects the renderer parts to reload for `stale_parts`: those whose reads name one of them as a dependency, or
  /// name a part depending on one (`LevelRenderSource::list_dependencies`). Sectors restream instead (`VIEW_PARTS`);
  /// the map and texture list belong to the page, and the start matters only on first show.
  pub fn select_reload(stale_parts: &[&str]) -> LevelParts {
    LevelPart::ALL
      .into_iter()
      .filter(|part| {
        WorldLevelRead::list_reloaded_by(*part).iter().any(|read| {
          SessionPartId::list_transitive(LevelRenderSource::list_dependencies(*read))
            .into_iter()
            .any(|dependency| stale_parts.contains(&dependency.get_name()))
        })
      })
      .collect()
  }
}
