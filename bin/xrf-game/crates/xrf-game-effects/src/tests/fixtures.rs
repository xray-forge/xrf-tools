use std::time::Duration;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_attributes::{AttributeRegistry, AttributeValues, CreatureAttributeChange, CreatureAttributes};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_world::{Online, Store};

use crate::active::active_effects::ActiveEffects;
use crate::active::effect_source::EffectSource;
use crate::definition::effect_definition::EffectDefinition;
use crate::definition::effect_definitions::EffectDefinitions;
use crate::definition::effect_id::EffectId;
use crate::system::effect_application::EffectApplication;
use crate::system::effect_event::EffectEvent;
use crate::system::effect_event_kind::EffectEventKind;
use crate::system::effect_time::EffectTime;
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

[effect.hunger]
duration = 60
clock = game
modifiers.1.attribute = power_restore
modifiers.1.magnitude = -0.001

[effect.hidden]
duration = infinite
stacking.group = visibility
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
  /// Moment on both clocks, with a tick of 10 ms; a test moves it.
  pub time: EffectTime,
}

impl Default for Scene {
  fn default() -> Self {
    Self {
      definitions: definitions(),
      registry: AttributeRegistry::default(),
      active: Store::default(),
      attributes: Store::default(),
      events: Vec::new(),
      time: EffectTime {
        simulation: LoopTime::new(Duration::from_millis(10)),
        game: 0,
      },
    }
  }
}

impl Scene {
  /// Returns the source of a use of the item of number `item`.
  pub(crate) fn source(item: u64) -> EffectSource {
    EffectSource::Item {
      item: ObjectId::of_raw(item).expect("an item's id"),
      entity: EntityName::new("test"),
    }
  }

  /// Puts the effects `names` on `target` as a use of item 1, and returns the changes left to other systems.
  pub(crate) fn put_on(&mut self, target: ObjectId, names: &[&str]) -> Vec<CreatureAttributeChange> {
    self.put_on_from(target, names, &Self::source(1))
  }

  /// Puts the effects `names` on `target` from `source`, and returns the changes left to other systems.
  pub(crate) fn put_on_from(
    &mut self,
    target: ObjectId,
    names: &[&str],
    source: &EffectSource,
  ) -> Vec<CreatureAttributeChange> {
    let effects: Vec<EffectId> = names.iter().map(|name| self.find(name)).collect();
    let mut changes: Vec<CreatureAttributeChange> = Vec::new();

    Effects::apply(
      EffectApplication {
        target,
        effects: &effects,
        source,
      },
      &mut changes,
      self.context(),
    );

    changes
  }

  /// Steps the effects at tick `tick`.
  pub(crate) fn step(&mut self, tick: u64) {
    self.time.simulation.tick = tick;

    Effects::step(self.context());
  }

  /// Returns the effect named `name`.
  pub(crate) fn find(&self, name: &str) -> EffectId {
    self.definitions.find(name).expect("a defined effect")
  }

  /// Returns the names of the effects on `target`, in order.
  pub(crate) fn list(&self, target: ObjectId) -> Vec<&str> {
    self.active.get(target).map_or_else(Vec::new, |row| {
      row
        .effects
        .iter()
        .filter_map(|held| self.definitions.get_name(held.effect))
        .collect()
    })
  }

  /// Returns the names of the effects told as `kind`, in order.
  pub(crate) fn list_told(&self, kind: EffectEventKind) -> Vec<&str> {
    self
      .events
      .iter()
      .filter(|event| event.kind == kind)
      .filter_map(|event| self.definitions.get_name(event.effect))
      .collect()
  }

  /// Returns the current attribute values of `target`.
  pub(crate) fn values(&self, target: ObjectId) -> AttributeValues<'_> {
    AttributeValues::new(&self.registry, self.attributes.get(target))
  }

  pub(crate) fn context(&mut self) -> EffectsContext<'_> {
    EffectsContext {
      definitions: &self.definitions,
      registry: &self.registry,
      active: &mut self.active,
      attributes: &mut self.attributes,
      events: &mut self.events,
      time: self.time,
    }
  }
}
