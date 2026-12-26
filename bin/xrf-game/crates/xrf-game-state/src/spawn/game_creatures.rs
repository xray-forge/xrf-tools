use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureBodies, CreatureShapes};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{CreatureHealthDefinitions, DefinedCreatures};
use xrf_game_navigation::{CreatureLocomotionDefinition, LocomotionSettings};
use xrf_spawn::{AlifeClass, ClsId};

use crate::spawn::creature_definition::CreatureDefinition;

/// Every creature a tree's definitions make: what each system takes of it, in a table by the section objects made of it
/// name.
#[derive(Clone, Debug, Default)]
pub struct GameCreatures {
  pub healths: Arc<DefinedCreatures>,
  pub shapes: Arc<CreatureShapes>,
  pub perceptions: Arc<BTreeMap<String, Arc<CreaturePerceptionDefinition>>>,
  pub staggers: Arc<BTreeMap<String, Arc<CreatureStaggerDefinition>>>,
  pub attacks: Arc<BTreeMap<String, Arc<CreatureAttackDefinition>>>,
  pub locomotions: Arc<BTreeMap<String, LocomotionSettings>>,
  /// Every section a creature is defined for.
  sections: BTreeSet<String>,
}

impl GameCreatures {
  /// Reads every creature of `loader` with the definitions it names, put under the sections `sections` says they are
  /// for. Immunities of a creature with no health are a warning.
  pub(crate) fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(loader);
    let bodies: CreatureBodies = CreatureBodies::read(loader);
    let perceptions: BTreeMap<String, Arc<CreaturePerceptionDefinition>> = loader.read_shared();
    let staggers: BTreeMap<String, Arc<CreatureStaggerDefinition>> = CreatureStaggerDefinition::read_all(loader);
    let attacks: BTreeMap<String, Arc<CreatureAttackDefinition>> = CreatureAttackDefinition::read_all(loader);
    let locomotions: BTreeMap<String, CreatureLocomotionDefinition> = loader.read();
    let creatures: BTreeMap<String, CreatureDefinition> = loader.read();

    for (name, creature) in &creatures {
      if creature.health.is_none() && creature.immunities.is_some() {
        loader.push_warning::<CreatureDefinition>(name, "names immunities and no health, so nothing harms it");
      }
    }

    let creatures: BTreeMap<String, CreatureDefinition> = sections.key_by_section(creatures);

    // A name nothing declares is a failure of the loader's own, so the creature is left out of that table here.
    Self {
      healths: Arc::new(DefinedCreatures::new(Self::collect(&creatures, |creature| {
        let immunities: Option<&str> = creature.immunities.as_ref().map(|immunities| immunities.get_name());

        healths.find(creature.health.as_ref()?.get_name(), immunities)
      }))),
      shapes: Arc::new(CreatureShapes::new(Self::collect(&creatures, |creature| {
        bodies.find(creature.body.as_ref()?.get_name())
      }))),
      perceptions: Arc::new(Self::collect(&creatures, |creature| {
        perceptions.get(creature.perception.as_ref()?.get_name()).cloned()
      })),
      staggers: Arc::new(Self::collect(&creatures, |creature| {
        staggers.get(creature.stagger.as_ref()?.get_name()).cloned()
      })),
      attacks: Arc::new(Self::collect(&creatures, |creature| {
        attacks.get(creature.attack.as_ref()?.get_name()).cloned()
      })),
      locomotions: Arc::new(Self::collect(&creatures, |creature| {
        let radius: Option<f32> = creature
          .body
          .as_ref()
          .and_then(|body| bodies.find(body.get_name()))
          .map(|shape| shape.radius);

        Some(LocomotionSettings::new(
          locomotions.get(creature.locomotion.as_ref()?.get_name())?,
          radius,
        ))
      })),
      sections: creatures.into_keys().collect(),
    }
  }

  /// Returns what `find` finds of each of `creatures`, by its section, without those it finds nothing of.
  fn collect<T>(
    creatures: &BTreeMap<String, CreatureDefinition>,
    find: impl Fn(&CreatureDefinition) -> Option<T>,
  ) -> BTreeMap<String, T> {
    creatures
      .iter()
      .filter_map(|(section, creature)| Some((section.clone(), find(creature)?)))
      .collect()
  }

  /// Returns the warning that `system` holds creature sections nothing defines; `None` where every one is defined.
  pub(crate) fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "creature",
      effect: "they neither move, attack nor take harm",
    }
    .run(
      system,
      |class| ClsId::from_class_name(class).is_some_and(|class| AlifeClass::from_cls_id(&class).is_creature()),
      |section| self.sections.contains(section),
    )
  }

  /// Logs how many creatures there are and how many have each part.
  pub(crate) fn log(&self) {
    log::info!(
      "Creatures: {} defined, {} with a health, {} with a body, {} notice others, {} stagger, {} attack with their \
       bodies, {} walk",
      self.sections.len(),
      self.healths.len(),
      self.shapes.len(),
      self.perceptions.len(),
      self.staggers.len(),
      self.attacks.len(),
      self.locomotions.len()
    );
  }
}
