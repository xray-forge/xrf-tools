use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry, ObjectVisual, StateDigest, StateHasher};
use xrf_game_world::Store;

use crate::body::creature_bodies_context::CreatureBodiesContext;
use crate::body::creature_body::CreatureBody;
use crate::hit_box::hit_box_cache::HitBoxCache;
use crate::hit_box::hit_box_set::HitBoxSet;

/// Creature bodies, a game loop system: gives every online creature the hitbox set of the visual its record names,
/// read through the cache the first time a visual is worn, so one spawned in play is hit as one placed at the start.
/// A creature that names no visual, or whose visual's skeleton does not read, has its reason kept and said at warning
/// level instead, never left silently unhittable; it is tried again once it comes back online. A creature with a body
/// changing its visual online is given the new one's set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureBodies {
  bodies: Store<CreatureBody>,
  /// Why each online creature without a body has none.
  missing: Store<String>,
}

impl CreatureBodies {
  /// Returns creature `id`'s body; `None` for one offline, not a creature or without one.
  pub fn get(&self, id: ObjectId) -> Option<&CreatureBody> {
    self.bodies.get(id)
  }

  pub fn get_bodies(&self) -> &Store<CreatureBody> {
    &self.bodies
  }

  /// Returns why each online creature without a body has none.
  pub fn get_missing(&self) -> &Store<String> {
    &self.missing
  }

  /// Creature `id`'s body from the visual its record names; why it has none when it names none or the visual's
  /// skeleton does not read.
  fn attach((id, objects): (ObjectId, &ObjectRegistry), hit_boxes: &mut HitBoxCache) -> Result<CreatureBody, String> {
    let visual: &ObjectVisual = objects
      .get_visuals()
      .get(id)
      .ok_or_else(|| format!("Creature {id} names no visual, so it has no body"))?;
    let set: Arc<HitBoxSet> = hit_boxes.find_or_read(&visual.name).map_err(|error| {
      format!(
        "Creature {id} wears '{}', whose skeleton does not read, so it has no body: {error}",
        visual.name
      )
    })?;

    Ok(CreatureBody {
      visual: Arc::clone(&visual.name),
      hit_boxes: set,
    })
  }

  /// Whether creature `id` needs its body read: it has none and no kept reason, or wears another visual than its body.
  fn needs_body(&self, (id, objects): (ObjectId, &ObjectRegistry)) -> bool {
    match self.bodies.get(id) {
      Some(body) => objects
        .get_visuals()
        .get(id)
        .is_some_and(|visual| visual.name != body.visual),
      None => !self.missing.contains(id),
    }
  }
}

impl StateDigest for CreatureBodies {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { bodies, missing } = self;

    bodies.digest(hasher);
    missing.digest(hasher);
  }
}

impl LoopSystem for CreatureBodies {
  /// No external commands: creatures coming online give their bodies.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = CreatureBodiesContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Gives each online creature without a body, or wearing a new visual, its body, in id order.
  fn step(
    &mut self,
    time: &LoopTime,
    CreatureBodiesContext { objects, hit_boxes }: CreatureBodiesContext<'_>,
  ) -> XrfResult<()> {
    for (id, _) in objects.get_online().iter() {
      if objects.get_creatures().get(id).is_none() || !self.needs_body((id, objects)) {
        continue;
      }

      match Self::attach((id, objects), hit_boxes) {
        Ok(body) => {
          self.bodies.insert(id, body, time.tick);
        }
        Err(reason) => {
          log::warn!("{reason}");
          self.bodies.remove(id);
          self.missing.insert(id, reason, time.tick);
        }
      }
    }

    Ok(())
  }

  /// Drops the bodies and kept reasons of creatures released or taken offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    self.bodies.forget(lifecycle);
    self.bodies.forget_offline(lifecycle);
    self.missing.forget(lifecycle);
    self.missing.forget_offline(lifecycle);
  }
}
