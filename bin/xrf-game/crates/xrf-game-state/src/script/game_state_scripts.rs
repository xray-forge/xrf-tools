use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_contract::Hit;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_hooks::Hook;
use xrf_game_objects::ObjectId;
use xrf_game_script::ScriptBinder;
use xrf_game_weapons::{WeaponEvent, WeaponEventKind};
use xrf_game_world::{Persistent, Store};
use xrf_spawn::AlifeClass;

use crate::script::before_hit_guards::{BeforeHitGuard, BeforeHitGuards};
use crate::script::game_object_api::GameObjectApi;
use crate::script::movement_listeners::MovementListeners;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::BinderUpdate;
use crate::script::script_event::ScriptEvent;
use crate::state::game_state::GameState;

impl GameState {
  /// Opens the world to scripts at `tick` until the API is closed.
  pub(crate) fn open_scripts(&mut self, tick: u64) -> GameObjectApi<'_> {
    GameObjectApi::new(
      &mut self.world,
      &self.static_data.items,
      &self.hooks,
      &mut self.script_callbacks,
      tick,
    )
  }

  /// Puts each of the tick's `hits` to the before-hit guard of its target's class, in order, as the engine asks before
  /// `ApplyScriptHit`: a guard may rewrite its hit and refuses it by returning false. The hits are listed before the
  /// world opens, so a guard runs with `&mut` access and no copy of them; with every guard at its default the world
  /// never opens. Returns the hits kept, as their guards left them.
  pub(crate) fn guard_hits(&mut self, hits: Vec<Hit>, tick: u64) -> Vec<Hit> {
    if self.hooks.before_hit.is_default() {
      return hits;
    }

    let mut api: GameObjectApi<'_> = self.open_scripts(tick);
    let hooks: &ResolvedHooks = api.hooks;
    let guards: &BeforeHitGuards = &hooks.before_hit;
    let mut kept: Vec<Hit> = Vec::with_capacity(hits.len());

    for mut hit in hits {
      let guard: Option<&Hook<BeforeHitGuard>> = api
        .get_class(hit.target)
        .and_then(|class: AlifeClass| guards.find(class))
        .filter(|guard| !guard.is_default());

      if let Some(guard) = guard {
        api.enter(hit.target);

        if !guard.get()(&mut api, &mut hit) {
          continue;
        }
      }

      kept.push(hit);
    }

    api.close();

    kept
  }

  /// Tells the movement listeners each jump and landing of the actor in the tick's movement events, in order, as
  /// the engine calls `CActor_on_jump` and `CActor_on_land` from the actor's movement. The events are read from their
  /// channel beside the open world, with no copy; with every listener at its default the world never opens.
  pub(crate) fn tell_movement(&mut self, tick: u64) {
    if self.hooks.movement.is_default() {
      return;
    }

    let Self {
      world,
      static_data,
      hooks,
      script_callbacks,
      channels,
      ..
    } = self;
    let mut api: GameObjectApi<'_> = GameObjectApi::new(world, &static_data.items, hooks, script_callbacks, tick);
    let listeners: &MovementListeners = &api.hooks.movement;

    for told in channels.movement_events.get() {
      let is_actor: bool = matches!(
        api.get_class(told.mover),
        Some(AlifeClass::SeActor | AlifeClass::ClearSkySeActor)
      );
      let Some(listener) = listeners.find(&told.event).filter(|_| is_actor) else {
        continue;
      };

      if !listener.is_default() {
        api.enter(told.mover);
        listener.get()(&mut api, &told.event);
      }
    }

    api.close();
  }

  /// Fires the hit callback on each creature the tick's damages struck and the death callback on each of its deaths,
  /// in order, after health took the tick's hits.
  pub(crate) fn fire_health_callbacks(&mut self, tick: u64) {
    if !self.has_script_callbacks() {
      return;
    }

    let damages: &[CreatureDamage] = self.channels.damages.get();
    let deaths: &[CreatureDeath] = self.channels.deaths.get();
    let hits = damages.iter().map(|damage| {
      (
        damage.hit.target,
        ScriptEvent::Hit {
          amount: damage.hit.power,
          who: damage.hit.owner,
          bone: damage.hit.bone.clone(),
        },
      )
    });
    let killed = deaths
      .iter()
      .map(|death| (death.creature, ScriptEvent::Death { killer: death.killer }));
    let events: Vec<(ObjectId, ScriptEvent)> = hits.chain(killed).collect();

    self.fire_callbacks(events, tick);
  }

  /// Fires the weapon fired callback on each holder whose weapon fired in the tick's weapon events, with the rounds
  /// left after the step, and the weapon jammed callback after each shot that jammed, in order.
  pub(crate) fn fire_weapon_callbacks(&mut self, tick: u64) {
    if !self.has_script_callbacks() {
      return;
    }

    let events: &[WeaponEvent] = self.channels.weapon_events.get();
    let mut fired: Vec<(ObjectId, ScriptEvent)> = Vec::new();

    for event in events {
      let WeaponEventKind::Shot { is_misfired, .. } = event.kind else {
        continue;
      };
      let rounds: u16 = self
        .world
        .objects
        .get_weapons()
        .get(event.weapon)
        .map_or(0, |weapon| weapon.rounds);

      fired.push((
        event.owner,
        ScriptEvent::WeaponFired {
          weapon: event.weapon,
          rounds,
        },
      ));

      if is_misfired {
        fired.push((event.owner, ScriptEvent::WeaponJammed { weapon: event.weapon }));
      }
    }

    self.fire_callbacks(fired, tick);
  }

  /// Runs every bound online object's binder update over the tick's `step`, in id order, as the script update phase:
  /// the update of the class its row names, none for a class no script defines. With no object bound it does nothing.
  pub(crate) fn step_script_update(&mut self, step: Duration, tick: u64) {
    let binders: &Store<ScriptBinder, Persistent> = &self.world.stores.scripts.binders;

    if binders.is_empty() {
      return;
    }

    // Listed before the world opens, so an object a binder binds updates from the next tick.
    let updates: Vec<(ObjectId, Arc<BinderUpdate>)> = binders
      .iter()
      .filter(|(object, _)| self.world.objects.is_online(*object))
      .filter_map(|(object, binder)| Some((object, Arc::clone(self.hooks.binders.get(&binder.class)?))))
      .collect();
    let mut api: GameObjectApi<'_> = self.open_scripts(tick);

    for (object, update) in updates {
      api.enter(object);
      update(&mut api, object, step);
    }

    api.close();
  }

  /// Warns, in one line, of the binder classes bound objects name and no script defines, as a save from a game with
  /// other scripts may: their objects keep their rows and are not updated.
  pub(crate) fn warn_unknown_binders(&self) {
    let unknown: BTreeSet<&str> = self
      .world
      .stores
      .scripts
      .binders
      .iter()
      .map(|(_, binder)| binder.class.as_str())
      .filter(|class| !self.hooks.binders.contains_key(*class))
      .collect();

    if !unknown.is_empty() {
      log::warn!("Objects bound to binder classes no script defines are not updated: {unknown:?}");
    }
  }

  /// Fires each of `events` on its object in order, the world open to scripts until the last returns.
  fn fire_callbacks(&mut self, events: Vec<(ObjectId, ScriptEvent)>, tick: u64) {
    if events.is_empty() {
      return;
    }

    let mut api: GameObjectApi<'_> = self.open_scripts(tick);

    for (object, event) in &events {
      api.fire(*object, event);
    }

    api.close();
  }

  /// Returns whether any callback is set, on an object or for every object.
  fn has_script_callbacks(&self) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.has_callbacks()
  }
}
