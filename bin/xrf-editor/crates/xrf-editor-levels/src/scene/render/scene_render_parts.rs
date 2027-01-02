use xrf_editor_core::session::SessionPart;
use xrf_world::{WorldLevelPart, WorldLevelParts};

use crate::scene::{SceneDrawnObjectsPart, SceneHelpersPart, SceneSpawnModelsPart, SceneSpawnVisualsPart};

/// Mapping from a scene's session parts to the renderer parts [`SceneRenderSource`](crate::scene::SceneRenderSource)
/// builds from them, used to reload after a commit.
pub(crate) struct SceneRenderParts;

impl SceneRenderParts {
  /// Selects the renderer parts to reload for `stale_parts` of a scene that was not read again.
  pub(crate) fn select_reload(stale_parts: &[&str]) -> WorldLevelParts {
    WorldLevelPart::ALL
      .into_iter()
      .filter(|part| {
        Self::list_read_from(*part)
          .iter()
          .any(|read| stale_parts.contains(read))
      })
      .collect()
  }

  /// Selects every renderer part the source draws, for a scene that was read again.
  ///
  /// Every session part is then new, and the change does not list those that were never built.
  pub(crate) fn select_drawn() -> WorldLevelParts {
    WorldLevelPart::ALL
      .into_iter()
      .filter(|part| !Self::list_read_from(*part).is_empty())
      .collect()
  }

  /// Lists the session parts the source builds `part` from, with their dependencies; empty for a part a scene does not
  /// draw.
  fn list_read_from(part: WorldLevelPart) -> &'static [&'static str] {
    match part {
      WorldLevelPart::Spawn => &[
        SceneDrawnObjectsPart::NAME,
        SceneSpawnModelsPart::NAME,
        SceneSpawnVisualsPart::NAME,
      ],
      WorldLevelPart::Helpers => &[
        SceneHelpersPart::NAME,
        SceneSpawnModelsPart::NAME,
        SceneSpawnVisualsPart::NAME,
      ],
      WorldLevelPart::Sectors
      | WorldLevelPart::Lights
      | WorldLevelPart::Particles
      | WorldLevelPart::Weather
      | WorldLevelPart::Motions
      | WorldLevelPart::Grass
      | WorldLevelPart::AiMap => &[],
    }
  }
}
