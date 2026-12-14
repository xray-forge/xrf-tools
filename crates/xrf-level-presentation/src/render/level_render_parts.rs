use xrf_level_source::{
  LevelCollisionPart, LevelDetailsPart, LevelEnvironmentPart, LevelGeometryPart, LevelGraphPart, LevelLightsPart,
  LevelObjectMotionsPart, LevelPlacementsPart, LevelSectionsPart, LevelSpawnPart, LevelSpawnVisualsPart,
  LevelSurfacesPart, LevelWeatherPart,
};
use xrf_renderer_contract::{LevelPart, LevelParts};
use xrf_session::{SessionId, SessionPart};

use crate::parts::{LevelAiMapPart, LevelHemiPart, LevelParticlesPart};
use crate::sound::LevelSoundFilesPart;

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

  /// Selects the renderer parts to reload for `stale_parts`. Sectors restream instead (`VIEW_PARTS`); the map and
  /// texture list belong to the page, and the start matters only on first show.
  pub fn select_reload(stale_parts: &[&str]) -> LevelParts {
    LevelPart::ALL
      .into_iter()
      .filter(|part| {
        Self::list_read_from(*part)
          .iter()
          .any(|read| stale_parts.contains(read))
      })
      .collect()
  }

  /// Lists the session parts `LevelRenderSource` reads `part` from; sectors have none (`VIEW_PARTS`).
  fn list_read_from(part: LevelPart) -> &'static [&'static str] {
    match part {
      LevelPart::Spawn => &[
        LevelSpawnPart::NAME,
        LevelSpawnVisualsPart::NAME,
        LevelSectionsPart::NAME,
        LevelCollisionPart::NAME,
        LevelHemiPart::NAME,
      ],
      LevelPart::Lights => &[
        LevelSpawnPart::NAME,
        LevelSpawnVisualsPart::NAME,
        LevelSectionsPart::NAME,
        LevelLightsPart::NAME,
      ],
      LevelPart::Particles => &[
        LevelSpawnPart::NAME,
        LevelSpawnVisualsPart::NAME,
        LevelSectionsPart::NAME,
        LevelEnvironmentPart::NAME,
        LevelCollisionPart::NAME,
        LevelHemiPart::NAME,
        LevelParticlesPart::NAME,
      ],
      LevelPart::Weather => &[
        LevelEnvironmentPart::NAME,
        LevelWeatherPart::NAME,
        LevelSoundFilesPart::NAME,
      ],
      LevelPart::Motions => &[LevelObjectMotionsPart::NAME],
      LevelPart::Grass => &[LevelDetailsPart::NAME],
      LevelPart::AiMap => &[LevelAiMapPart::NAME],
      LevelPart::Helpers => &[
        LevelSpawnPart::NAME,
        LevelGraphPart::NAME,
        LevelPlacementsPart::NAME,
        LevelSectionsPart::NAME,
        LevelSoundFilesPart::NAME,
      ],
      LevelPart::Sectors => &[],
    }
  }
}
