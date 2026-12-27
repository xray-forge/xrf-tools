use std::time::Duration;

use xrf_game_contract::Hit;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_script::{GameObjectApi, ScriptCallbacks, ScriptContext, ScriptEvent, ScriptHooks, ScriptObjectEvent};
use xrf_game_weapons::{WeaponEvent, WeaponEventKind};
use xrf_game_world::GameWorld;

use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Opens the world to scripts at `tick` until the API is closed.
  pub(crate) fn open_scripts(&mut self, tick: u64) -> GameObjectApi<'_> {
    Self::open_world(
      &mut self.world,
      &self.static_data.items,
      &self.hooks.scripts,
      &mut self.script_callbacks,
      tick,
    )
  }

  /// Returns `hits` as the before-hit guards of their targets' classes leave them, without those a guard refused.
  pub(crate) fn guard_hits(&mut self, hits: Vec<Hit>, tick: u64) -> Vec<Hit> {
    self.open_scripts(tick).guard_hits(hits)
  }

  /// Tells the movement listeners of the actor's jumps and landings this tick.
  pub(crate) fn tell_movement(&mut self, tick: u64) {
    let Self {
      world,
      static_data,
      hooks,
      script_callbacks,
      channels,
      ..
    } = self;

    Self::open_world(world, &static_data.items, &hooks.scripts, script_callbacks, tick)
      .tell_movement(channels.movement_events.get());
  }

  /// Fires the hit callback for each of the tick's damages, then the death callback for each of its deaths.
  pub(crate) fn fire_health_callbacks(&mut self, tick: u64) {
    if !self.has_script_callbacks() {
      return;
    }

    let damages: &[CreatureDamage] = self.channels.damages.get();
    let deaths: &[CreatureDeath] = self.channels.deaths.get();
    let hits = damages.iter().map(|damage| ScriptObjectEvent {
      object: damage.hit.target,
      event: ScriptEvent::Hit {
        amount: damage.hit.power,
        who: damage.hit.owner,
        bone: damage.hit.bone.clone(),
      },
    });
    let killed = deaths.iter().map(|death| ScriptObjectEvent {
      object: death.creature,
      event: ScriptEvent::Death { killer: death.killer },
    });
    let events: Vec<ScriptObjectEvent> = hits.chain(killed).collect();

    self.open_scripts(tick).fire_all(&events);
  }

  /// Fires the weapon fired callback for each shot of the tick, with the rounds left after the step, and the weapon
  /// jammed callback after a shot that jammed.
  pub(crate) fn fire_weapon_callbacks(&mut self, tick: u64) {
    if !self.has_script_callbacks() {
      return;
    }

    let events: &[WeaponEvent] = self.channels.weapon_events.get();
    let mut fired: Vec<ScriptObjectEvent> = Vec::new();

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

      fired.push(ScriptObjectEvent {
        object: event.owner,
        event: ScriptEvent::WeaponFired {
          weapon: event.weapon,
          rounds,
        },
      });

      if is_misfired {
        fired.push(ScriptObjectEvent {
          object: event.owner,
          event: ScriptEvent::WeaponJammed { weapon: event.weapon },
        });
      }
    }

    self.open_scripts(tick).fire_all(&fired);
  }

  /// Runs the binder update of every bound online object over the tick's `step`.
  pub(crate) fn step_script_update(&mut self, step: Duration, tick: u64) {
    self.open_scripts(tick).update_binders(step);
  }

  /// Returns whether any callback is set, on an object or globally.
  fn has_script_callbacks(&self) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.scripts.has_callbacks()
  }

  /// Lends scripts their parts of `world` at `tick`, apart from the state's other fields.
  fn open_world<'w>(
    world: &'w mut GameWorld<GameStores>,
    items: &'w ItemDefinitions,
    hooks: &'w ScriptHooks,
    callbacks: &'w mut ScriptCallbacks,
    tick: u64,
  ) -> GameObjectApi<'w> {
    let GameWorld {
      objects,
      player,
      random,
      stores,
    } = world;

    GameObjectApi::new(ScriptContext {
      objects,
      player: *player,
      random,
      stores: &mut stores.scripts,
      requests: &mut stores.requests,
      killed: &mut stores.health.killed,
      callbacks,
      hooks,
      items,
      tick,
    })
  }
}
