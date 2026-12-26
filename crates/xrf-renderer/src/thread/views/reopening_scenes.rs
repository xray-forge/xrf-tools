use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::RenderSceneId;

use crate::scene::level::level_scene::LevelScene;
use crate::scene::texture::texture_cache::TextureCache;

/// Scenes that were shown when the GPU was released, each held back after recreation until it is complete, so a restart
/// does not show the level streaming in.
///
/// A scene is held for at most `WAIT_MOST` from its first recreated frame, not counting the GPU's start and retries.
#[derive(Default)]
pub(crate) struct ReopeningScenes {
  /// Held scenes, with the time each was first requested after its recreation.
  held: HashMap<RenderSceneId, Option<Instant>>,
}

impl ReopeningScenes {
  /// Longest time a recreated scene is held back.
  pub(crate) const WAIT_MOST: Duration = Duration::from_secs(10);

  /// Holds `scenes` back after their GPU was released.
  pub(crate) fn hold(&mut self, scenes: impl IntoIterator<Item = RenderSceneId>) {
    self.held.extend(scenes.into_iter().map(|scene| (scene, None)));
  }

  pub(crate) fn is_held(&self, scene: RenderSceneId) -> bool {
    self.held.contains_key(&scene)
  }

  /// Returns whether a held scene, recreated as `level`, may be shown: when it is complete or `WAIT_MOST` has passed.
  ///
  /// Releasing it logs the wait and, if it is incomplete, what is missing.
  pub(crate) fn release(&mut self, scene: RenderSceneId, level: &LevelScene, textures: &TextureCache) -> bool {
    let Some(asked) = self.held.get_mut(&scene) else {
      return true;
    };
    let waited: Duration = asked.get_or_insert_with(Instant::now).elapsed();
    let is_ready: bool = level.is_ready(textures);

    if !is_ready && waited < Self::WAIT_MOST {
      return false;
    }

    self.held.remove(&scene);

    match is_ready {
      true => log::info!(
        "Level shown again {} ms after its scene was made again",
        waited.as_millis()
      ),
      false => log::warn!(
        "Level shown again {} ms after its scene was made again, before it is whole: {}",
        waited.as_millis(),
        level.describe_pending(textures)
      ),
    }

    true
  }

  /// Drops scenes the world no longer streams.
  pub(crate) fn retain(&mut self, live: &HashSet<RenderSceneId>) {
    self.held.retain(|scene, _| live.contains(scene));
  }
}
