use xrf_editor_core::session::SessionPart;
use xrf_renderer_contract::{LevelPart, LevelParts};

use crate::scene::{SceneDrawnObjectsPart, SceneHelpersPart, SceneSpawnModelsPart, SceneSpawnVisualsPart};

/// Mapping from a scene's session parts to the renderer parts [`SceneRenderSource`](crate::scene::SceneRenderSource)
/// reads from them, which a commit moving those parts reloads.
pub(crate) struct SceneRenderParts;

impl SceneRenderParts {
  /// Selects the renderer parts to reload for `stale_parts`, of a scene whose value was kept.
  pub(crate) fn select_reload(stale_parts: &[&str]) -> LevelParts {
    LevelPart::ALL
      .into_iter()
      .filter(|part| {
        Self::list_read_from(*part)
          .iter()
          .any(|read| stale_parts.contains(read))
      })
      .collect()
  }

  /// Selects every renderer part the source draws, for a scene whose value was derived again: each session part went
  /// with it, those never built too, which a change does not name stale.
  pub(crate) fn select_drawn() -> LevelParts {
    LevelPart::ALL
      .into_iter()
      .filter(|part| !Self::list_read_from(*part).is_empty())
      .collect()
  }

  /// Lists the session parts the source reads `part` from, the parts those read from included; none for a part it
  /// draws nothing of, which no commit reloads.
  fn list_read_from(part: LevelPart) -> &'static [&'static str] {
    match part {
      LevelPart::Spawn => &[
        SceneDrawnObjectsPart::NAME,
        SceneSpawnModelsPart::NAME,
        SceneSpawnVisualsPart::NAME,
      ],
      LevelPart::Helpers => &[
        SceneHelpersPart::NAME,
        SceneSpawnModelsPart::NAME,
        SceneSpawnVisualsPart::NAME,
      ],
      LevelPart::Sectors
      | LevelPart::Lights
      | LevelPart::Particles
      | LevelPart::Weather
      | LevelPart::Motions
      | LevelPart::Grass
      | LevelPart::AiMap => &[],
    }
  }
}
