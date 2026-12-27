use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::Hit;
use xrf_game_facts::FactValues;
use xrf_game_health::{CreatureDamage, CreatureDeath};
use xrf_game_movement::MoverEvent;
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  GameObjectApi, GameQueryContext, LogicStep, RuleDefinitions, RuleStates, RuleTrace, ScriptContext, ScriptEvent,
  ScriptObjectEvent,
};
use xrf_game_weapons::{WeaponEvent, WeaponEventKind};
use xrf_game_world::GameWorld;

use crate::state::game_state::GameState;

impl GameState {
  /// Returns the game as conditions and value queries read it.
  pub fn get_query_context(&self) -> GameQueryContext<'_> {
    GameQueryContext {
      objects: &self.world.objects,
      player: self.world.player,
      facts: FactValues::new(&self.static_data.facts, &self.progress.facts),
    }
  }

  /// Opens the world to scripts at `tick` until the API is closed.
  pub(crate) fn open_scripts(&mut self, tick: u64) -> GameObjectApi<'_> {
    let GameWorld {
      objects,
      player,
      random,
      stores,
    } = &mut self.world;

    GameObjectApi::new(ScriptContext {
      objects,
      player: *player,
      facts: &mut self.progress.facts,
      fact_definitions: &self.static_data.facts,
      random,
      stores: &mut stores.scripts,
      requests: &mut stores.requests,
      killed: &mut stores.health.killed,
      callbacks: &mut self.script_callbacks,
      hooks: &self.hooks.scripts,
      items: &self.static_data.items,
      tick,
    })
  }

  /// Returns `hits` as the before-hit guards of their targets' classes leave them, without those a guard refused.
  pub(crate) fn guard_hits(&mut self, hits: Vec<Hit>, tick: u64) -> Vec<Hit> {
    self.open_scripts(tick).guard_hits(hits)
  }

  /// Tells the movement listeners of the actor's jumps and landings this tick.
  pub(crate) fn tell_movement(&mut self, tick: u64) {
    // Copied, as scripts take the state while they hear of them; most ticks have none.
    let events: Vec<MoverEvent> = self.channels.movement_events.get().to_vec();

    self.open_scripts(tick).tell_movement(&events);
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

  /// Runs the world's rules on the tick's deaths, the facts changed since they last ran and the time.
  pub(crate) fn step_logic(&mut self, step: Duration, tick: u64) {
    let deaths: Vec<ObjectId> = self.channels.deaths.get().iter().map(|death| death.creature).collect();
    let rules: Arc<RuleDefinitions> = Arc::clone(&self.static_data.world_rules);
    // Taken out while the rules run, as the actions they run are lent the rest of the game.
    let mut states: RuleStates = std::mem::take(&mut self.progress.world_rules);
    let mut trace: RuleTrace = std::mem::take(&mut self.rule_trace);

    LogicStep {
      rules: &rules,
      states: &mut states,
      trace: &mut trace,
      deaths: &deaths,
      step,
    }
    .run(self.open_scripts(tick));

    self.progress.world_rules = states;
    self.rule_trace = trace;
  }

  /// Returns whether any callback is set, on an object or globally.
  fn has_script_callbacks(&self) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.scripts.has_callbacks()
  }
}
