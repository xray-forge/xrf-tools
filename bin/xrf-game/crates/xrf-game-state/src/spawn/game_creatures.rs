use std::sync::Arc;

use xray_spawn::{AlifeClass, ClsId};
use xrf_collections::BTreeMap;
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureBodies, CreatureShapes};
use xrf_game_config::{ConfigFile, ConfigIssue, SectionDefinitionCheck, SectionNames, Severity};
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{CreatureHealthDefinitions, DefinedCreatures};
use xrf_game_inventory::{CreatureInventories, CreatureInventoryDefinition, Loadouts, SupplyList};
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
  pub inventories: Arc<CreatureInventories>,
  pub loadouts: Arc<Loadouts>,
}

impl GameCreatures {
  /// Reads every creature of `loader` with the definitions it names, keyed by their `sections`.
  ///
  /// A creature with immunities but no health gets a warning, and so does one with a loadout but no inventory.
  pub(crate) fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(loader);
    let bodies: CreatureBodies = CreatureBodies::read(loader);
    let perceptions: BTreeMap<String, Arc<CreaturePerceptionDefinition>> = loader.read_shared();
    let staggers: BTreeMap<String, Arc<CreatureStaggerDefinition>> = CreatureStaggerDefinition::read_all(loader);
    let attacks: BTreeMap<String, Arc<CreatureAttackDefinition>> = CreatureAttackDefinition::read_all(loader);
    let locomotions: BTreeMap<String, CreatureLocomotionDefinition> = loader.read();
    let inventories: BTreeMap<String, Arc<CreatureInventoryDefinition>> = loader.read_shared();
    let loadouts: BTreeMap<String, Arc<SupplyList>> = Loadouts::read_all(loader, sections);
    let creatures: BTreeMap<String, CreatureDefinition> = loader.read();

    for (name, creature) in &creatures {
      if creature.health.is_none() && creature.immunities.is_some() {
        loader.push_warning::<CreatureDefinition>(name, "names immunities and no health, so nothing harms it");
      }

      if creature.inventory.is_none() && creature.loadout.is_some() {
        loader.push_warning::<CreatureDefinition>(name, "names a loadout and no inventory, so it starts with nothing");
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
      inventories: Arc::new(CreatureInventories::new(Self::collect(&creatures, |creature| {
        inventories.get(creature.inventory.as_ref()?.get_name()).cloned()
      }))),
      loadouts: Arc::new(Loadouts::new(
        loadouts,
        Self::collect(&creatures, |creature| {
          creature
            .loadout
            .as_ref()
            .map(|loadout| String::from(loadout.get_name()))
        }),
      )),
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

  /// Returns a warning at the first section of `system` that is the player's by its creature type and has no inventory;
  /// `None` when each has one.
  pub(crate) fn check_player(&self, system: &ConfigFile) -> Option<ConfigIssue> {
    system
      .get_section_names()
      .find(|section| self.types.get(section) == Some(CreatureType::Actor) && self.inventories.get(section).is_none())
      .map(|section| ConfigIssue {
        file: String::from(system.get_path()),
        section: Some(String::from(section)),
        key: None,
        message: String::from("has a creature definition that names no inventory, so the player holds no items"),
        severity: Severity::Warning,
      })
  }

  /// Logs the number of creatures and of each part.
  pub(crate) fn log(&self) {
    log::info!(
      "Creatures: {} defined, {} with a health, {} with a body, {} notice others, {} stagger, {} attack with their \
       bodies, {} walk, {} have an inventory, {} start with a loadout",
      self.types.len(),
      self.healths.len(),
      self.shapes.len(),
      self.perceptions.len(),
      self.staggers.len(),
      self.attacks.len(),
      self.locomotions.len(),
      self.inventories.len(),
      self.loadouts.count_creatures()
    );
  }
}
