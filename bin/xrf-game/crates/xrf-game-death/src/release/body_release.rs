use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::loot::death_loot_config::DeathLootConfig;
use crate::release::body_release_scene::BodyReleaseScene;
use crate::release::corpse::Corpse;
use crate::release::corpses::Corpses;

/// Release rule for the bodies of dead stalkers, as xrf-engine's `ReleaseBodyManager`.
///
/// It limits the number of corpses. Over the limit, it releases the farthest corpses that have lain long enough and are
/// not near the player.
pub struct BodyRelease;

impl BodyRelease {
  /// Returns whether `body` may ever be released (`canReleaseObjectCorpse`): it has no story id and carries no
  /// `[keep_items]` item, in a bag or not.
  ///
  /// Info portions are not modelled, so none keeps a body. xrf-engine checks only the items of an online body, but this
  /// checks those of any body, because the registry has them.
  pub fn can_release(objects: &ObjectRegistry, loot: &DeathLootConfig, body: ObjectId) -> bool {
    objects
      .get_records()
      .get(body)
      .is_some_and(|record| record.story_id.is_none())
      && !objects.iter_carried(body).any(|item| {
        objects
          .get_records()
          .get(item)
          .is_some_and(|record| loot.is_kept(&record.entity))
      })
  }

  /// Returns the bodies to release and removes them from `corpses` (`releaseCorpses`). First it removes bodies that are
  /// no longer creatures.
  ///
  /// It picks the farthest releasable body for each one over the limit. It picks fewer where fewer may go, and none
  /// within the limit.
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

  /// Returns the farthest corpse from the player that may be released, the first dead among equals
  /// (`getFarthestCorpseToRelease`).
  ///
  /// It must be dead for at least `idle_after_death`, lie farther than `min_distance`, and be allowed by the scene.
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

  /// Returns the squared distance from the player to the body of `corpse`, or `None` for a body that is no longer dead
  /// or has no place.
  fn find_distance_squared(corpse: &Corpse, scene: &BodyReleaseScene<'_>) -> Option<f32> {
    if scene.objects.get_creatures().get(corpse.body)?.is_alive() {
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

  /// Returns whether `corpse` has lain for at least `idle_after_death` at the scene's tick.
  fn is_idle(corpse: &Corpse, scene: &BodyReleaseScene<'_>) -> bool {
    let ticks: u32 = u32::try_from(scene.tick.saturating_sub(corpse.died)).unwrap_or(u32::MAX);

    scene.step.saturating_mul(ticks) >= scene.config.idle_after_death
  }
}
