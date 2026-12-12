use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_config::DeathLootConfig;
use crate::release::body_release_scene::BodyReleaseScene;
use crate::release::corpse::Corpse;
use crate::release::corpses::Corpses;

/// Body release's rule, as xrf-engine's `ReleaseBodyManager` keeps the corpses lying at once under a cap: a dead
/// stalker's body is registered unless it may never go, and once more lie than the cap allows, the farthest that lay
/// long enough beyond the player's reach go, one for each body over it.
pub struct BodyRelease;

impl BodyRelease {
  /// Whether `body` may ever be released, as `canReleaseObjectCorpse` decides: no story id and no item `[keep_items]`
  /// names held. Info portions are not modelled, so none keeps a body; xrf-engine asks only an online body's items, this
  /// any body's, as the registry holds them.
  pub fn can_release(objects: &ObjectRegistry, loot: &DeathLootConfig, body: ObjectId) -> bool {
    objects
      .get_records()
      .get(body)
      .is_some_and(|record| record.story_id.is_none())
      && !objects.get_children(body).iter().any(|item| {
        objects
          .get_records()
          .get(*item)
          .is_some_and(|record| loot.is_kept(&record.section))
      })
  }

  /// Forgets the registered bodies that are no longer creatures, then picks a body to release for each one over the cap,
  /// the farthest that may go first (`releaseCorpses`), and forgets the ones it picks. Fewer go when fewer may, and none
  /// while the cap holds.
  pub fn pick(corpses: &mut Corpses, scene: &BodyReleaseScene<'_>) -> Vec<ObjectId> {
    corpses.retain(|corpse| scene.objects.get_creatures().get(corpse.body).is_some());

    let over: usize = corpses.len().saturating_sub(scene.config.max_bodies);
    let mut released: Vec<ObjectId> = Vec::with_capacity(over);

    for _ in 0..over {
      let Some(body) = Self::find_farthest(corpses, scene) else {
        break;
      };

      corpses.remove(body);
      released.push(body);
    }

    released
  }

  /// Finds the farthest corpse from the player that may go (`getFarthestCorpseToRelease`): dead, lain at least
  /// `idle_after_death`, farther than `min_distance`, and let go by the scene; the first of equals, in death order.
  fn find_farthest(corpses: &Corpses, scene: &BodyReleaseScene<'_>) -> Option<ObjectId> {
    let mut farthest: Option<ObjectId> = None;
    let mut reach: f32 = scene.config.min_distance * scene.config.min_distance;

    for corpse in corpses.get_list() {
      let Some(distance) = Self::find_distance_squared(corpse, scene) else {
        continue;
      };

      if distance > reach && Self::is_idle(corpse, scene) && (scene.can_release)(corpse.body) {
        reach = distance;
        farthest = Some(corpse.body);
      }
    }

    farthest
  }

  /// Returns the squared distance from the player to `corpse`'s body; `None` for a body no longer dead or placed.
  fn find_distance_squared(corpse: &Corpse, scene: &BodyReleaseScene<'_>) -> Option<f32> {
    let health: f32 = scene.objects.get_creatures().get(corpse.body)?.health;

    if health > 0.0 {
      return None;
    }

    Some(
      scene
        .objects
        .get_place(corpse.body)?
        .position
        .distance_squared(scene.player),
    )
  }

  /// Whether `corpse` has lain at least `idle_after_death` by the scene's tick.
  fn is_idle(corpse: &Corpse, scene: &BodyReleaseScene<'_>) -> bool {
    let ticks: u32 = u32::try_from(scene.tick.saturating_sub(corpse.died)).unwrap_or(u32::MAX);

    scene.step.saturating_mul(ticks) >= scene.config.idle_after_death
  }
}
