use xrf_level_source::{LevelGeometryPart, LevelSurfacesPart};
use xrf_renderer_contract::{LevelPart, LevelParts};
use xrf_session::{SessionId, SessionPart, SessionPartId};
use xrf_world::WorldLevelRead;

use crate::render::LevelRenderSource;

/// Mapping from a level's session parts to its renderer scene.
pub struct LevelRenderParts;

impl LevelRenderParts {
  /// Parts whose staleness restreams the scene instead of reloading packages (`SessionChange::is_view_renewed`).
  ///
  /// Texture changes keep the scene, since the texture watcher reloads them.
  pub const VIEW_PARTS: &'static [&'static str] = &[LevelGeometryPart::NAME, LevelSurfacesPart::NAME];

  /// Formats the scene key shared by all sources of a session's level.
  pub fn format_scene_key(session_id: SessionId) -> String {
    format!("level {session_id}")
  }

  /// Selects the renderer parts to reload for `stale_parts`: those whose reads depend on one of them, directly or not.
  ///
  /// Sectors restream instead ([`Self::VIEW_PARTS`]). The map, the texture list and the start select nothing, as they
  /// are no renderer part.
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
