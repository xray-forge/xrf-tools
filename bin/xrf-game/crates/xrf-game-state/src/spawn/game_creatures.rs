use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_behaviour::{CreaturePerceptionDefinition, PerceptionDefinitions};
use xrf_game_collision::{CreatureBodies, CreatureShapes};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{CreatureHealthDefinitions, DefinedCreatures};
use xrf_spawn::{AlifeClass, ClsId};

use crate::spawn::creature_definition::CreatureDefinition;

/// Every creature a tree's definitions make: what each system takes of it, in a table of that system's by the section
/// objects made of it name.
#[derive(Clone, Debug, Default)]
pub struct GameCreatures {
  pub healths: Arc<DefinedCreatures>,
  pub shapes: Arc<CreatureShapes>,
  pub perceptions: Arc<PerceptionDefinitions>,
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
    let creatures: BTreeMap<String, CreatureDefinition> = loader.read();

    for (name, creature) in &creatures {
      if creature.health.is_none() && creature.immunities.is_some() {
        loader.push_warning::<CreatureDefinition>(name, "names immunities and no health, so nothing harms it");
      }
    }

    let creatures: BTreeMap<String, CreatureDefinition> = sections.key_by_section(creatures);

    // A name nothing declares is a failure of the loader's own, so the creature is left out of that table here.
    Self {
      healths: Arc::new(DefinedCreatures::new(creatures.iter().filter_map(
        |(section, creature)| {
          let health: &str = creature.health.as_ref()?.get_name();
          let immunities: Option<&str> = creature.immunities.as_ref().map(|immunities| immunities.get_name());

          Some((section.clone(), healths.find(health, immunities)?))
        },
      ))),
      shapes: Arc::new(CreatureShapes::new(creatures.iter().filter_map(
        |(section, creature)| Some((section.clone(), bodies.find(creature.body.as_ref()?.get_name())?)),
      ))),
      perceptions: Arc::new(PerceptionDefinitions::new(creatures.iter().filter_map(
        |(section, creature)| {
          let perception: &str = creature.perception.as_ref()?.get_name();

          Some((section.clone(), Arc::clone(perceptions.get(perception)?)))
        },
      ))),
      sections: creatures.into_keys().collect(),
    }
  }

  /// Returns the warning that `system` holds creature sections nothing defines; `None` where every one is defined.
  pub(crate) fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "creature",
      effect: "nothing harms, meets or is noticed by them",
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
      "Creatures: {} defined, {} with a health, {} with a body, {} that notice others",
      self.sections.len(),
      self.healths.len(),
      self.shapes.len(),
      self.perceptions.len()
    );
  }
}
