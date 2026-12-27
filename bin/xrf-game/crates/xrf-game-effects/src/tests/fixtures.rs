use std::time::Duration;

use xrf_game_attributes::{AttributeRegistry, AttributeValues, CreatureAttributeChange, CreatureAttributes};
use xrf_game_definition::{DefinitionKinds, DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, Store};

use crate::active::active_effects::ActiveEffects;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_id::EffectId;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effects::Effects;
use crate::system::effects_context::EffectsContext;

/// Effects of Call of Pripyat's food and medicine, reduced to what the tests use, and an effect for each policy.
pub(crate) const EFFECTS: &str = "\
[effect.bread]
changes.1.attribute = satiety
changes.1.amount = 0.6

[effect.bread_health]
duration = 5
modifiers.1.attribute = health_restore
modifiers.1.magnitude = 0.002
stacking.group = health

[effect.vodka]
changes.1.attribute = satiety
changes.1.amount = -0.2
changes.2.attribute = alcohol
changes.2.amount = 0.1

[effect.medkit_health]
duration = 10
modifiers.1.attribute = health_restore
modifiers.1.magnitude = 0.01
stacking.group = health

[effect.medkit_bleeding]
duration = 10
modifiers.1.attribute = wounds_healing
modifiers.1.magnitude = 0.005
stacking.group = bleeding

[effect.medkit_script]
changes.1.attribute = health
changes.1.amount = 0.5
changes.2.attribute = wounds
changes.2.amount = 0.1

[effect.drug_booster]
duration = 300
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 20

[effect.stacking]
duration = 10
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5
stacking.policy = stack
stacking.limit = 2

[effect.extending]
duration = 10
modifiers.1.attribute = carry_weight
modifiers.1.magnitude = 5
stacking.policy = extend_duration
";

/// Reads the effects of `text`, a definition file, and returns them with each issue as a line.
pub(crate) fn read(text: &str) -> (EffectDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<EffectDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("effects.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );
  let definitions: EffectDefinitions = EffectDefinitions::read(&mut loader, &AttributeRegistry::default());

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

/// Returns the definitions of `EFFECTS`.
pub(crate) fn definitions() -> EffectDefinitions {
  let (definitions, issues): (EffectDefinitions, Vec<String>) = read(EFFECTS);

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}

/// World rows of the effects, with the events and the changes left to other systems.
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
  /// Puts the effects `names` on `target` at `tick`, and returns the changes left to other systems.
  pub(crate) fn put_on(&mut self, target: ObjectId, names: &[&str], tick: u64) -> Vec<CreatureAttributeChange> {
    let effects: Vec<EffectId> = names
      .iter()
      .map(|name| self.definitions.find(name).expect("a defined effect"))
      .collect();

    Effects::apply(
      EffectApplication {
        target,
        effects: &effects,
        source: "test",
      },
      self.context(tick),
    );

    std::mem::take(&mut self.changes)
  }

  /// Steps the effects from `tick` by `step` of real time.
  pub(crate) fn step(&mut self, tick: u64, step: Duration) {
    Effects::step(&LoopTime { tick, step }, self.context(tick));
  }

  /// Returns the current attribute values of `target`.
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
