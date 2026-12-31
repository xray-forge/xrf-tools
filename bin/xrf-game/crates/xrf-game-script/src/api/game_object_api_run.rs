use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::{CreatureType, Hit};
use xrf_game_hooks::Hook;
use xrf_game_movement::MoverEvent;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::binder::binder_update::BinderUpdate;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::function::action::game_action_command::GameActionCommand;
use crate::function::action::game_action_error::GameActionError;
use crate::hooks::before_hit_guards::{BeforeHitGuard, BeforeHitGuards};
use crate::hooks::movement_listeners::MovementListeners;

/// Runs of the game's scripts, each a whole yield. They take the API by value, so no script can start one.
impl GameObjectApi<'_> {
  /// Runs the before-hit guard of each hit's target class over `hits`, in order, and returns the hits kept, as the
  /// guards left them.
  pub fn guard_hits(mut self, hits: Vec<Hit>) -> Vec<Hit> {
    let guards: &BeforeHitGuards = &self.context.hooks.before_hit;

    if guards.is_default() {
      return hits;
    }

    let mut kept: Vec<Hit> = Vec::with_capacity(hits.len());

    for mut hit in hits {
      let guard: Option<&Hook<BeforeHitGuard>> = self
        .get_creature_type(hit.target)
        .and_then(|r#type: CreatureType| guards.find(r#type))
        .filter(|guard| !guard.is_default());

      if let Some(guard) = guard {
        self.enter(hit.target);

        if !guard.get()(&mut self, &mut hit) {
          continue;
        }
      }

      kept.push(hit);
    }

    self.close();

    kept
  }

  /// Calls the movement listeners for each jump and landing of the actor in `events`, in order (`CActor_on_jump`,
  /// `CActor_on_land`).
  pub fn tell_movement(mut self, events: &[MoverEvent]) {
    let listeners: &MovementListeners = &self.context.hooks.movement;

    if listeners.is_default() {
      return;
    }

    for told in events {
      let is_actor: bool = self.get_creature_type(told.mover) == Some(CreatureType::Actor);
      let Some(listener) = listeners.find(&told.event).filter(|_| is_actor) else {
        continue;
      };

      if !listener.is_default() {
        self.enter(told.mover);
        listener.get()(&mut self, &told.event);
      }
    }

    self.close();
  }

  /// Runs the action that `command` calls.
  ///
  /// # Errors
  ///
  /// Returns the reason it is not done.
  pub fn run_command(mut self, command: &GameActionCommand) -> Result<(), GameActionError> {
    let outcome: Result<(), GameActionError> = command.run(&mut self);

    self.close();

    outcome
  }

  /// Fires each of `events` on its object, in order.
  pub fn fire_all(mut self, events: &[ScriptObjectEvent]) {
    for ScriptObjectEvent { object, event } in events {
      self.fire(*object, event);
    }

    self.close();
  }

  /// Runs the binder update of every bound online object over the tick's `step`, in id order; an object whose class no
  /// script defines is skipped.
  pub fn update_binders(mut self, step: Duration) {
    // Listed before any runs, so an object bound by a binder updates from the next tick.
    let updates: Vec<(ObjectId, Arc<BinderUpdate>)> = self
      .context
      .stores
      .binders
      .iter()
      .filter(|(object, _)| self.context.objects.is_online(*object))
      .filter_map(|(object, binder)| Some((object, Arc::clone(self.context.hooks.binders.get(&binder.class)?))))
      .collect();

    for (object, update) in updates {
      self.enter(object);
      update(&mut self, object, step);
    }

    self.close();
  }
}
