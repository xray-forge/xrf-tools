use std::time::Duration;

use xrf_game_attributes::{AttributeRegistry, AttributeValues, CreatureAttributeChange, CreatureAttributes};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};

use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effects::Effects;
use crate::system::effects_context::EffectsContext;

/// Call of Pripyat's consumables as xrf-engine's `items\consumable.ltx` writes them, trimmed to the keys read, each
/// class written out since a parsed file resolves no parents.
pub(crate) const CONSUMABLES: &str = "\
[booster]
class = S_FOOD
boost_health_restore = 0.0
boost_time = 0.0
eat_health = 0
eat_satiety = 0
wounds_heal_perc = 0
[bread]
class = S_FOOD
boost_health_restore = 0.002
boost_time = 5.0
eat_satiety = 0.6
[vodka]
class = S_FOOD
boost_radiation_restore = 0.005
boost_time = 5.0
eat_alcohol = 0.1
eat_satiety = -0.2
[medkit]
class = S_FOOD
boost_bleeding_restore = 0.005
boost_health_restore = 0.01
boost_time = 10.0
[medkit_script]
class = S_FOOD
eat_health = 0.5
eat_max_power = 0.1
wounds_heal_perc = 0.1
[drug_booster]
class = S_FOOD
boost_max_weight = 20.0
boost_time = 300.0
[drug_psy_blockade]
class = S_FOOD
boost_telepat_immunity = 0.05
boost_time = 60.0
[wpn_pm]
class = WP_PM
";

/// The definitions of `CONSUMABLES`.
pub(crate) fn definitions() -> EffectDefinitions {
  EffectDefinitions::read(
    &ConfigFile::parse("system.ltx", CONSUMABLES).expect("the consumables"),
    &AttributeRegistry::default(),
    &mut ConfigIssues::default(),
  )
}

/// `CONSUMABLES`' effects and the world's rows they write, with the events told and the changes left to other systems.
pub(crate) struct Scene {
  pub definitions: EffectDefinitions,
  pub registry: AttributeRegistry,
  pub active: Store<ActiveEffects, Online>,
  pub attributes: Store<CreatureAttributes, Online>,
  pub events: Vec<EffectEvent>,
  pub changes: Vec<CreatureAttributeChange>,
}

impl Default for Scene {
  fn default() -> Self {
    Self {
      definitions: definitions(),
      registry: AttributeRegistry::default(),
      active: Store::default(),
      attributes: Store::default(),
      events: Vec::new(),
      changes: Vec::new(),
    }
  }
}

impl Scene {
  /// Uses an item of `section` on `target` at `tick`, returning the changes it left to other systems.
  pub(crate) fn use_item(&mut self, target: ObjectId, section: &str, tick: u64) -> Vec<CreatureAttributeChange> {
    let effects: Vec<_> = self.definitions.get_item(section).to_vec();

    Effects::apply(
      EffectApplication {
        target,
        effects: &effects,
        source: section,
      },
      self.context(tick),
    );

    std::mem::take(&mut self.changes)
  }

  /// Steps effects from `tick` by `step` of real time.
  pub(crate) fn step(&mut self, tick: u64, step: Duration) {
    Effects::step(&LoopTime { tick, step }, self.context(tick));
  }

  /// Returns `target`'s current attribute values.
  pub(crate) fn values(&self, target: ObjectId) -> AttributeValues<'_> {
    AttributeValues::new(&self.registry, self.attributes.get(target))
  }

  fn context(&mut self, tick: u64) -> EffectsContext<'_> {
    EffectsContext {
      definitions: &self.definitions,
      registry: &self.registry,
      active: &mut self.active,
      attributes: &mut self.attributes,
      events: &mut self.events,
      changes: &mut self.changes,
      tick,
    }
  }
}
