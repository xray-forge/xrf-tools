use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectRegistry, ObjectVisual};
use xrf_game_serialization::StateSerialize;
use xrf_game_world::{Online, Store};

use crate::body::bone_error::BoneError;
use crate::body::creature_bodies_context::CreatureBodiesContext;
use crate::body::creature_body::CreatureBody;
use crate::model::body_model::BodyModel;
use crate::model::body_model_cache::BodyModelCache;

/// Loop system that gives every online creature the body model of the visual its record names.
///
/// A model is read through the cache when a creature first wears its visual. A creature without a visual, or whose
/// visual's skeleton cannot be read, has no body and cannot be hit. The reason is kept and logged as a warning, and the
/// creature is tried again when it next comes online. A change of visual gives an online creature a new body.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureBodies {
  bodies: Store<CreatureBody, Online>,
  /// Reason why each online creature without a body has none.
  missing: Store<String, Online>,
}

impl CreatureBodies {
  /// Returns the body of creature `id`, or `None` for an object that is offline, no creature or without a body.
  pub fn get(&self, id: ObjectId) -> Option<&CreatureBody> {
    self.bodies.get(id)
  }

  /// Returns the name of the bone `bone`, in any case, as the body of creature `id` has it. Wounds tell bones apart by
  /// it.
  ///
  /// # Errors
  ///
  /// Returns an error for a creature without a body now, and for a bone that its body lacks.
  pub fn find_bone_name(&self, id: ObjectId, bone: &str) -> Result<&str, BoneError> {
    let body: &CreatureBody = self.get(id).ok_or(BoneError::NoBody { creature: id.get_raw() })?;

    (0..)
      .map_while(|index| body.model.get_bone_name(index))
      .find(|name| name.eq_ignore_ascii_case(bone))
      .ok_or_else(|| BoneError::NoBone {
        creature: id.get_raw(),
        bone: String::from(bone),
      })
  }

  pub fn get_bodies(&self) -> &Store<CreatureBody, Online> {
    &self.bodies
  }

  /// Returns the reason for each online creature without a body.
  pub fn get_missing(&self) -> &Store<String, Online> {
    &self.missing
  }

  /// Returns whether the next step reads a body: some online creature has none, or wears another visual.
  pub fn needs_bodies(&self, objects: &ObjectRegistry) -> bool {
    objects
      .get_online()
      .iter()
      .any(|(id, _)| objects.get_creatures().get(id).is_some() && self.needs_body(id, objects))
  }

  /// Creates the body of creature `id` from the visual its record names. Fails with the reason when it names none or
  /// the visual's skeleton cannot be read.
  fn attach(id: ObjectId, objects: &ObjectRegistry, models: &mut BodyModelCache) -> Result<CreatureBody, String> {
    let visual: &ObjectVisual = objects
      .get_visuals()
      .get(id)
      .ok_or_else(|| format!("Creature {id} names no visual, so it has no body"))?;
    let model: Arc<BodyModel> = models.find_or_read(&visual.name).map_err(|error| {
      format!(
        "Creature {id} wears '{}', whose skeleton does not read, so it has no body: {error}",
        visual.name
      )
    })?;

    Ok(CreatureBody {
      visual: Arc::clone(&visual.name),
      model,
    })
  }

  /// Returns whether creature `id` needs its body read: it has neither a body nor a kept reason, or it wears another
  /// visual.
  fn needs_body(&self, id: ObjectId, objects: &ObjectRegistry) -> bool {
    match self.bodies.get(id) {
      Some(body) => objects
        .get_visuals()
        .get(id)
        .is_some_and(|visual| visual.name != body.visual),
      None => !self.missing.contains(id),
    }
  }
}

impl LoopSystem for CreatureBodies {
  /// The system takes no commands. Creatures that come online get their bodies in its step.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = CreatureBodiesContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Gives a body to each online creature without one or with a new visual, in id order.
  fn step(
    &mut self,
    time: &LoopTime,
    CreatureBodiesContext { objects, models }: CreatureBodiesContext<'_>,
  ) -> XrfResult<()> {
    for (id, _) in objects.get_online().iter() {
      if objects.get_creatures().get(id).is_none() || !self.needs_body(id, objects) {
        continue;
      }

      match Self::attach(id, objects, models) {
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

  /// Removes the bodies and kept reasons of creatures that were released or went offline.
  fn apply_deferred(&mut self, lifecycle: &ObjectLifecycle) {
    let Self { bodies, missing } = self;

    bodies.forget(lifecycle);
    missing.forget(lifecycle);
  }
}
