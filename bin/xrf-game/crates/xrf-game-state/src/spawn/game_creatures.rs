use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_animation::{
  AnimationConfig, CreatureDeathMotions, CreatureGait, CreatureGaits, CreatureKind as MotionKind,
};
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::{CreatureBodies, CreatureShapes};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{BodyZones, CreatureType, CreatureTypes, EntityReferences, ItemTypes};
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{
  ArmorDefinitions, CreatureHealthDefinitions, CreatureVisualDefinition, DefinedCreatures, DefinedVisual,
  DefinedVisuals,
};
use xrf_game_inventory::{CreatureInventories, CreatureInventoryDefinition, Loadouts, SupplyList};
use xrf_game_navigation::{CreatureLocomotionDefinition, LocomotionSettings};
use xrf_game_objects::EntityName;
use xrf_game_relations::{CreatureSpecies, RelationDefinitions};

use crate::spawn::creature_definition::CreatureDefinition;
use crate::spawn::creature_kind::CreatureKind;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;

/// Creatures of a tree's definitions, as one table per system, each keyed by entity but for the visuals they wear.
#[derive(Clone, Debug, Default)]
pub struct GameCreatures {
  /// Type of every entity that is a creature.
  pub types: Arc<CreatureTypes>,
  pub species: Arc<CreatureSpecies>,
  pub healths: Arc<DefinedCreatures>,
  /// Protection that visuals give, by the name of their definition.
  pub visuals: Arc<DefinedVisuals>,
  pub shapes: Arc<CreatureShapes>,
  pub perceptions: Arc<BTreeMap<EntityName, Arc<CreaturePerceptionDefinition>>>,
  pub staggers: Arc<BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>>,
  pub attacks: Arc<BTreeMap<EntityName, Arc<CreatureAttackDefinition>>>,
  pub locomotions: Arc<BTreeMap<EntityName, LocomotionSettings>>,
  pub inventories: Arc<CreatureInventories>,
  pub loadouts: Arc<Loadouts>,
}

impl GameCreatures {
  /// Reads every creature of `loader` with the definitions it names, and the inventories and loadouts of `entities`,
  /// each by entity. `types` tells the items that loadouts may list. `visuals` name their armour among `armors`, and
  /// hits and staggers their bones by `zones`. `relations` have their species.
  ///
  /// A creature with immunities but no health gets a warning, and so does an actor whose entity names no inventory, and
  /// a creature that is no person whose entity names a faction.
  pub(crate) fn read(
    loader: &mut DefinitionLoader,
    entities: &GameEntities,
    types: &ItemTypes,
    visuals: &BTreeMap<String, CreatureVisualDefinition>,
    armors: &ArmorDefinitions,
    zones: &BodyZones,
    relations: &RelationDefinitions,
  ) -> Self {
    let healths: CreatureHealthDefinitions = CreatureHealthDefinitions::read(loader, zones);
    let bodies: CreatureBodies = CreatureBodies::read(loader);
    let perceptions: BTreeMap<String, Arc<CreaturePerceptionDefinition>> = loader.read_shared();
    let staggers: BTreeMap<String, Arc<CreatureStaggerDefinition>> = CreatureStaggerDefinition::read_all(loader, zones);
    let attacks: BTreeMap<String, Arc<CreatureAttackDefinition>> = CreatureAttackDefinition::read_all(loader);
    let locomotions: BTreeMap<String, CreatureLocomotionDefinition> = loader.read();
    let inventories: BTreeMap<String, Arc<CreatureInventoryDefinition>> = loader.read_shared();
    let loadouts: BTreeMap<String, Arc<SupplyList>> = Loadouts::read_all(loader, types);
    let creatures: BTreeMap<String, CreatureDefinition> = loader.read();

    for (name, creature) in &creatures {
      if creature.health.is_none() && creature.immunities.is_some() {
        loader.push_warning::<CreatureDefinition>(name, "names immunities and no health, so nothing harms it");
      }
    }

    let references: EntityReferences<CreatureKind> = entities.list_references(|entity| entity.creature.as_ref());

    references.check_used(loader, &creatures);

    let creatures: BTreeMap<EntityName, CreatureDefinition> = references.key_by_entity(&creatures);

    for (name, entity) in entities.iter() {
      let Some(creature) = creatures.get(name) else {
        continue;
      };

      if entity.faction.is_some() && !matches!(creature.r#type, CreatureType::Actor | CreatureType::Stalker) {
        loader.push_warning::<EntityDefinition>(
          name.as_str(),
          "names a faction and is neither an actor nor a stalker, so others judge it as a person",
        );
      }

      if creature.r#type == CreatureType::Actor && entity.inventory.is_none() {
        loader.push_warning::<EntityDefinition>(
          name.as_str(),
          "is an actor and names no inventory, so the player holds no items",
        );
      }
    }

    // The loader reports undeclared names as failures; here the creature is only left out of that table.
    Self {
      types: Arc::new(CreatureTypes::new(Self::collect(&creatures, |creature| {
        Some(creature.r#type)
      }))),
      species: Arc::new(CreatureSpecies::new(
        &relations.species,
        Self::collect(&creatures, |creature| {
          creature
            .species
            .as_ref()
            .map(|species| String::from(species.get_name()))
        }),
      )),
      healths: Arc::new(DefinedCreatures::new(Self::collect(&creatures, |creature| {
        let immunities: Option<&str> = creature.immunities.as_ref().map(|immunities| immunities.get_name());

        healths.find(creature.r#type, creature.health.as_ref()?.get_name(), immunities)
      }))),
      visuals: Arc::new(DefinedVisuals::new(visuals.iter().map(|(name, visual)| {
        let armor: Option<&str> = visual.armor.as_ref().map(|armor| armor.get_name());
        let immunities: Option<&str> = visual.immunities.as_ref().map(|immunities| immunities.get_name());

        (
          name.clone(),
          DefinedVisual {
            immunities: immunities.and_then(|name| healths.find_immunities(name)).cloned(),
            armor: armor.and_then(|name| armors.find(name)).cloned(),
          },
        )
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
      inventories: Arc::new(CreatureInventories::new(
        entities
          .list_references(|entity| entity.inventory.as_ref())
          .key_by_entity(&inventories),
      )),
      loadouts: Arc::new(Loadouts::new(
        loadouts.clone(),
        entities
          .list_references(|entity| entity.loadout.as_ref())
          .key_by_entity(&loadouts),
      )),
    }
  }

  /// Returns the result of `find` for each of `creatures`, by entity, without the empty ones.
  fn collect<T>(
    creatures: &BTreeMap<EntityName, CreatureDefinition>,
    find: impl Fn(&CreatureDefinition) -> Option<T>,
  ) -> BTreeMap<EntityName, T> {
    creatures
      .iter()
      .filter_map(|(entity, creature)| Some((entity.clone(), find(creature)?)))
      .collect()
  }

  /// Reads how the creatures that walk move and fall: their gaits, and the death motions that their config sections in
  /// `system` name, found by `entities`.
  pub(crate) fn read_animation(&self, system: &ConfigFile, entities: &GameEntities) -> AnimationConfig {
    AnimationConfig {
      gaits: Arc::new(self.create_gaits()),
      deaths: Arc::new(self.read_death_motions(system, entities)),
    }
  }

  /// Returns the body kind and speeds of every walking creature whose type has motions.
  fn create_gaits(&self) -> CreatureGaits {
    CreatureGaits::new(
      self
        .locomotions
        .iter()
        .filter_map(|(entity, settings)| {
          Some((
            entity.clone(),
            CreatureGait {
              kind: MotionKind::of_type(self.types.get(entity)?)?,
              walk_speed: settings.max_walk_speed,
              run_speed: settings.max_run_speed,
            },
          ))
        })
        .collect(),
    )
  }

  /// Returns the death motions of every walking creature, from the `random_death_animations` of its
  /// config section.
  fn read_death_motions(&self, system: &ConfigFile, entities: &GameEntities) -> CreatureDeathMotions {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let death_motions: CreatureDeathMotions = CreatureDeathMotions::new(
      self
        .locomotions
        .keys()
        .filter_map(|entity| {
          let motions: Vec<Arc<str>> = system
            .read_section(entities.get_section(entity), &mut issues)?
            .read_names(CreatureDeathMotions::RANDOM_KEY)
            .into_iter()
            .map(Arc::from)
            .collect();

          (!motions.is_empty()).then(|| (entity.clone(), motions))
        })
        .collect(),
    );

    log::info!(
      "{} of {} walking creatures name death motions",
      death_motions.len(),
      self.locomotions.len()
    );

    death_motions
  }

  /// Logs the number of creatures and of each part.
  pub(crate) fn log(&self) {
    log::info!(
      "Creatures: {} defined, {} with a species, {} with a health, {} visuals protect, {} with a body, \
       {} notice others, {} stagger, {} attack with their bodies, {} walk, {} have an inventory, \
       {} start with a loadout",
      self.types.len(),
      self.species.len(),
      self.healths.len(),
      self.visuals.len(),
      self.shapes.len(),
      self.perceptions.len(),
      self.staggers.len(),
      self.attacks.len(),
      self.locomotions.len(),
      self.inventories.len(),
      self.loadouts.count_entities()
    );
  }
}
