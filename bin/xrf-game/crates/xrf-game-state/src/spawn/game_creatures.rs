use std::sync::Arc;

use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureBodies, CreatureShapes};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames};
use xrf_game_contract::CreatureTypes;
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{CreatureHealthDefinitions, DefinedCreatures};
use xrf_game_navigation::{CreatureLocomotionDefinition, LocomotionSettings};

use crate::spawn::creature_definition::CreatureDefinition;

/// Creatures of a tree's definitions, as one table per system, each keyed by section.
#[derive(Clone, Debug, Default)]
pub struct GameCreatures {
  /// Type of every section with a creature definition.
  pub types: Arc<CreatureTypes>,
  pub healths: Arc<DefinedCreatures>,
  pub shapes: Arc<CreatureShapes>,
  pub perceptions: Arc<BTreeMap<String, Arc<CreaturePerceptionDefinition>>>,
  pub staggers: Arc<BTreeMap<String, Arc<CreatureStaggerDefinition>>>,
  pub attacks: Arc<BTreeMap<String, Arc<CreatureAttackDefinition>>>,
  pub locomotions: Arc<BTreeMap<String, LocomotionSettings>>,
}

impl GameCreatures {
  /// Reads every creature of `loader` with the definitions it names, keyed by their `sections`.
  ///
  /// A creature with immunities but no health gets a warning.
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

    // The loader reports undeclared names as failures; here the creature is only left out of that table.
    Self {
      types: Arc::new(CreatureTypes::new(Self::collect(&creatures, |creature| {
        Some(creature.r#type)
      }))),
      healths: Arc::new(DefinedCreatures::new(Self::collect(&creatures, |creature| {
        let immunities: Option<&str> = creature.immunities.as_ref().map(|immunities| immunities.get_name());

        healths.find(creature.r#type, creature.health.as_ref()?.get_name(), immunities)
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
    }
  }

  /// Returns the result of `find` for each of `creatures`, by section, without the empty ones.
  fn collect<T>(
    creatures: &BTreeMap<String, CreatureDefinition>,
    find: impl Fn(&CreatureDefinition) -> Option<T>,
  ) -> BTreeMap<String, T> {
    creatures
      .iter()
      .filter_map(|(section, creature)| Some((section.clone(), find(creature)?)))
      .collect()
  }

  /// Returns a warning at the first creature section of `system` without a definition; `None` when all have one.
  ///
  /// A section of X-Ray's own trader class counts as one, since it is imported only once made a stalker.
  pub(crate) fn check_sections(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    SectionDefinitionCheck {
      kind: "creature",
      effect: "they neither move, attack nor take harm",
    }
    .run(
      system,
      |class| {
        ClsId::from_class_name(class)
          .map(|class| AlifeClass::from_cls_id(&class))
          .is_some_and(|class| class.is_creature() || class == AlifeClass::CseAlifeTrader)
      },
      |section| self.types.get(section).is_some(),
    )
  }

  /// Logs the number of creatures and of each part.
  pub(crate) fn log(&self) {
    log::info!(
      "Creatures: {} defined, {} with a health, {} with a body, {} notice others, {} stagger, {} attack with their \
       bodies, {} walk",
      self.types.len(),
      self.healths.len(),
      self.shapes.len(),
      self.perceptions.len(),
      self.staggers.len(),
      self.attacks.len(),
      self.locomotions.len()
    );
  }
}
