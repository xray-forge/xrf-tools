use std::sync::Arc;

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_definition::DefinitionNames;
use xrf_error::{XrfError, XrfResult};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{ExplosionDefinition, ExplosionDefinitions, ProjectileDefinition, ProjectileDefinitions};
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::CreatureBodyDefinition;
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_contract::{BodyZoneDefinition, BodyZones, ItemType};
use xrf_game_death::{LootCountsDefinition, LootCountsDefinitions};
use xrf_game_definition::{DefinitionKind, DefinitionKinds, DefinitionLoader, DefinitionType};
use xrf_game_effects::{EffectDefinition, EffectDefinitions};
use xrf_game_expression::Condition;
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_graph::WorldGraph;
use xrf_game_health::{
  ArmorDefinition, ArmorDefinitions, CreatureHealthDefinition, CreatureVisualDefinition, HealthConfigs, HitImmunities,
  RankImmunity,
};
use xrf_game_inventory::{
  CreatureInventoryDefinition, EquipTypeDefinition, InventoryConfig, ItemDefinition, ItemDefinitions,
  LoadoutDefinition, SlotDefinition, SlotDefinitions,
};
use xrf_game_navigation::CreatureLocomotionDefinition;
use xrf_game_objects::EntityName;
use xrf_game_script::{
  ConditionReads, EventChecks, EventDefinition, EventDefinitions, RuleDefinition, RuleDefinitions,
  StateMachineDefinition, StateMachineDefinitions, WorldRead,
};
use xrf_game_simulation::SquadDescription;
use xrf_game_volumes::LevelVolume;
use xrf_game_weapons::{
  AmmoDefinition, WeaponAttachmentDefinition, WeaponAttribute, WeaponDefinition, WeaponDefinitions, WeaponHudDefinition,
};
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::ModelSchemas;
use xrf_sound_definition::{SoundDefinitions, SoundSchemas};
use xrf_text::EditDistance;

use crate::damage::damage_type_definition::DamageTypeDefinition;
use crate::damage::damage_type_definitions::DamageTypeDefinitions;
use crate::difficulty::difficulty_definition::DifficultyDefinition;
use crate::difficulty::difficulty_definitions::DifficultyDefinitions;
use crate::input::input_action_definition::InputActionDefinition;
use crate::input::input_action_definitions::InputActionDefinitions;
use crate::scenario::scenario_definition::ScenarioDefinition;
use crate::scenario::scenario_kind::ScenarioKind;
use crate::spawn::creature_definition::CreatureDefinition;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_creatures::GameCreatures;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::level::level_contents::LevelContents;
use crate::spawn::level::level_definition::LevelDefinition;
use crate::spawn::level::level_definitions::LevelDefinitions;
use crate::spawn::new_game::new_game::NewGame;
use crate::spawn::new_game::new_game_definition::NewGameDefinition;
use crate::spawn::new_game::new_game_definitions::NewGameDefinitions;
use crate::spawn::new_game::new_game_options::NewGameOptions;
use crate::spawn::patrol::patrol_definition::PatrolDefinition;
use crate::spawn::placement::placement_definition::PlacementDefinition;
use crate::spawn::placement::placement_definitions::PlacementDefinitions;

/// Definitions of a tree, one field per kind, but for what is read with each level ([`LevelContents`]).
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  /// Built-in attributes, those of the damage types and those of firearms.
  pub attributes: AttributeRegistry,
  pub damage_types: Arc<DamageTypeDefinitions>,
  pub effects: EffectDefinitions,
  pub slots: Arc<SlotDefinitions>,
  /// Actions of the controls beside those the game has itself.
  pub input_actions: InputActionDefinitions,
  /// Shared between every started game and the screens that list items.
  pub items: Arc<ItemDefinitions>,
  pub weapons: Arc<WeaponDefinitions>,
  pub explosions: Arc<ExplosionDefinitions>,
  pub projectiles: Arc<ProjectileDefinitions>,
  /// Zones of a body, by which armour, hits and staggers name its bones.
  pub body_zones: Arc<BodyZones>,
  pub armors: Arc<ArmorDefinitions>,
  pub loot_counts: Arc<LootCountsDefinitions>,
  pub difficulties: Arc<DifficultyDefinitions>,
  pub creatures: GameCreatures,
  pub entities: Arc<GameEntities>,
  pub facts: Arc<FactDefinitions>,
  pub events: Arc<EventDefinitions>,
  pub state_machines: Arc<StateMachineDefinitions>,
  pub rules: Arc<RuleDefinitions>,
  pub new_games: NewGameDefinitions,
  pub levels: LevelDefinitions,
  pub placements: PlacementDefinitions,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, made for [`Self::list_kinds`], which keeps the issues.
  ///
  /// `system` is the tree's resolved `system.ltx`, whose sections entities are named after; `None` when it does
  /// not resolve. A definition that is read with its level, the sounds or the models is a failure here.
  pub fn read(loader: &mut DefinitionLoader, system: Option<&ConfigFile>) -> Self {
    let sounds: LtxSchemaSet = SoundSchemas::create();
    let models: LtxSchemaSet = ModelSchemas::create();

    loader.refuse_other_kinds(
      |kind| !LevelContents::owns_kind(kind),
      "is read with its level: put it in a file under definitions\\levels\\<level>\\",
    );
    loader.refuse_other_kinds(
      |kind| kind != ScenarioKind::NAME,
      "is a test and no part of the game: put it in a file outside the tree, and name that to 'run-scenarios'",
    );
    loader.refuse_other_kinds(
      |kind| sounds.find_kind(kind).is_none(),
      &format!(
        "is read with the sounds: put it in a file under {}\\",
        SoundDefinitions::DIRECTORY
      ),
    );
    loader.refuse_other_kinds(
      |kind| models.find_kind(kind).is_none(),
      &format!(
        "is read with the models: put it in a file under {}\\",
        ModelSchemas::DIRECTORY
      ),
    );

    let entities: GameEntities = GameEntities::read(loader, SectionNames::of_system(system));
    // What declares attributes comes before what modifies them.
    let mut attributes: AttributeRegistry = AttributeRegistry::default();
    let damage_types: DamageTypeDefinitions = DamageTypeDefinitions::read(loader, &mut attributes);

    WeaponAttribute::declare_all(&mut attributes);

    let slots: SlotDefinitions = SlotDefinitions::read(loader);
    let input_actions: InputActionDefinitions = InputActionDefinitions::read(loader, &slots);
    let mut items: ItemDefinitions = ItemDefinitions::read(
      loader,
      &entities.list_references(|entity| entity.item.as_ref()),
      &attributes,
      &slots,
    );
    let projectiles: ProjectileDefinitions =
      ProjectileDefinitions::read(loader, &entities.list_references(|entity| entity.projectile.as_ref()));
    let weapons: WeaponDefinitions = WeaponDefinitions::read(
      loader,
      &entities.list_references(|entity| entity.weapon.as_ref()),
      &entities.list_references(|entity| entity.ammo.as_ref()),
      &entities.list_references(|entity| entity.weapon_attachment.as_ref()),
      |entity| projectiles.get(entity).is_some(),
    );

    for (entity, weapon) in weapons.get_weapons() {
      items = items.with_ammo_classes(entity, weapon.ammo_classes.clone());
    }

    let explosions: ExplosionDefinitions =
      ExplosionDefinitions::read(loader, &entities.list_references(|entity| entity.explosion.as_ref()));
    let visuals: BTreeMap<String, CreatureVisualDefinition> = loader.read();
    let body_zones: BodyZones = BodyZones::read(loader);
    let armors: ArmorDefinitions = ArmorDefinitions::read(
      loader,
      &entities.list_references(|entity| entity.armor.as_ref()),
      &visuals,
      &body_zones,
      &damage_types.get_rules(&attributes),
    );
    let loot_counts: LootCountsDefinitions = LootCountsDefinitions::read(loader, items.get_types());
    let difficulties: DifficultyDefinitions = DifficultyDefinitions::read(loader);
    let effects: EffectDefinitions = EffectDefinitions::read(loader, &attributes);
    let creatures: GameCreatures =
      GameCreatures::read(loader, &entities, items.get_types(), &visuals, &armors, &body_zones);
    // Read after those, as a fact may name a definition of any of them.
    let facts: FactDefinitions = FactDefinitions::read(loader);
    let events: EventDefinitions = EventDefinitions::read(loader, &facts);
    // Read last, as both name facts, events and what they may name, and a rule asks for states of state machines.
    let state_machines: StateMachineDefinitions = StateMachineDefinitions::read(loader, &facts, &events);
    let rules: RuleDefinitions = RuleDefinitions::read(loader, &facts, &events, &state_machines);

    let new_games: NewGameDefinitions = NewGameDefinitions::read(loader, &creatures.types, &difficulties, &facts);
    let levels: LevelDefinitions = LevelDefinitions::read(loader);
    let placements: PlacementDefinitions =
      PlacementDefinitions::read(loader, &entities, &slots, &items, &weapons, &creatures.types);

    state_machines.check_graphs(loader, &rules);
    EventChecks {
      events: &events,
      rules: &rules,
      state_machines: &state_machines,
    }
    .check(loader);

    // After a failure what is missing may be what was refused.
    if !loader.has_failures() {
      Self::check_items(loader, &entities, &items, &weapons, &armors, &slots);
      Self::check_counts::<RuleDefinition>(loader, &items, Self::list_rule_conditions(&rules));
      Self::check_counts::<StateMachineDefinition>(loader, &items, Self::list_transition_conditions(&state_machines));
    }

    Self {
      attributes,
      damage_types: Arc::new(damage_types),
      effects,
      slots: Arc::new(slots),
      input_actions,
      items: Arc::new(items),
      weapons: Arc::new(weapons),
      explosions: Arc::new(explosions),
      projectiles: Arc::new(projectiles),
      body_zones: Arc::new(body_zones),
      armors: Arc::new(armors),
      loot_counts: Arc::new(loot_counts),
      difficulties: Arc::new(difficulties),
      creatures,
      entities: Arc::new(entities),
      facts: Arc::new(facts),
      events: Arc::new(events),
      state_machines: Arc::new(state_machines),
      rules: Arc::new(rules),
      new_games,
      levels,
      placements,
    }
  }

  /// Returns the names of every definition, which those read with a level may name.
  pub fn get_names(&self) -> &DefinitionNames {
    self.facts.get_definition_names()
  }

  /// Settles the new game that `options` choose, with what they leave out as the definition they name has it, and each
  /// difficulty named by neither at its default preset.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a new game, a difficulty or a preset that no definition declares, and for values of
  /// difficulties that do not read.
  pub fn resolve_new_game(&self, options: NewGameOptions) -> XrfResult<NewGame> {
    let mut game: NewGame = self.new_games.resolve(options)?;

    self.difficulties.complete(&mut game.rules.difficulties);
    self
      .difficulties
      .join(&game.rules.difficulties, self.get_names())
      .map_err(|error| XrfError::invalid(format!("the new game cannot start: {error}")))?;

    Ok(game)
  }

  /// Creates the configs by which creatures are hurt and heal, with the rank factors of `ranks`.
  pub(crate) fn create_health_configs(&self, ranks: RankImmunity) -> HealthConfigs {
    HealthConfigs::new(
      self.damage_types.get_rules(&self.attributes),
      Arc::clone(&self.creatures.healths),
      Arc::clone(&self.creatures.visuals),
      ranks,
      Arc::clone(&self.armors),
    )
  }

  /// Creates the config by which creatures carry items.
  pub(crate) fn create_inventory_config(&self) -> InventoryConfig {
    InventoryConfig {
      slots: Arc::clone(&self.slots),
      creatures: Arc::clone(&self.creatures.inventories),
      loadouts: Arc::clone(&self.creatures.loadouts),
    }
  }

  /// Places the objects of the whole world in the levels of `graph`, with a line for each of their levels that it
  /// lacks.
  pub fn place(&self, graph: &WorldGraph) -> GamePlacements {
    let mut placed: GamePlacements = GamePlacements::default();

    self.placements.place(graph, &mut placed);

    placed
  }

  /// Creates the volumes of `level`: those of the whole world's objects on it, and those of its own `contents`.
  pub fn create_volumes(&self, level: &str, contents: &LevelContents) -> Vec<LevelVolume> {
    self
      .placements
      .create_volumes(level)
      .chain(contents.placements.create_volumes(level))
      .collect()
  }

  /// Returns a line for each volume that a rule or a state machine names and that neither the whole world nor any of
  /// `levels`, the contents of them all, places.
  pub fn list_unknown_volumes<'a>(&'a self, levels: impl IntoIterator<Item = &'a LevelContents>) -> Vec<String> {
    let rules = Self::list_rule_conditions(&self.rules).map(|(name, condition)| (format!("rule.{name}"), condition));
    let state_machines = Self::list_transition_conditions(&self.state_machines)
      .map(|(name, condition)| (format!("state_machine.{name}"), condition));

    self.find_unknown_volumes(rules.chain(state_machines), levels)
  }

  /// Returns a line for each volume that `conditions`, given with the keys of their definitions, name and that nothing
  /// places.
  pub(crate) fn find_unknown_volumes<'a>(
    &'a self,
    conditions: impl Iterator<Item = (String, &'a Condition)>,
    levels: impl IntoIterator<Item = &'a LevelContents>,
  ) -> Vec<String> {
    let known: BTreeSet<&str> = levels
      .into_iter()
      .flat_map(|contents| contents.placements.list_volumes())
      .chain(self.placements.list_volumes())
      .collect();

    conditions
      .map(|(name, condition)| (name, ConditionReads::of(condition).tracked))
      .flat_map(|(name, reads)| {
        reads.into_iter().filter_map(move |read| match read {
          WorldRead::Volume(volume) => Some((name.clone(), volume)),
          _ => None,
        })
      })
      .filter(|(_, volume)| !known.contains(volume.as_ref()))
      .map(
        |(name, volume)| match EditDistance::find_closest(&volume, known.iter().copied()) {
          Some(closest) => {
            format!("[{name}] asks for the volume '{volume}', which no level has; did you mean '{closest}'?")
          }
          None => format!("[{name}] asks for the volume '{volume}', which no level has"),
        },
      )
      .collect()
  }

  /// Returns a line for each of `squads`, by section, that no entity is declared for, and for each of their members
  /// whose entity is no creature.
  pub(crate) fn list_idle_squads(&self, squads: &BTreeMap<String, SquadDescription>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut members: BTreeSet<&str> = BTreeSet::new();

    for (section, squad) in squads {
      if self.entities.get(&EntityName::new(section)).is_none() {
        lines.push(format!(
          "squad [{section}] has no entity, so it is never updated offline"
        ));
      }

      members.extend(squad.members.iter().chain(&squad.random_members).map(String::as_str));
    }

    lines.extend(
      members
        .into_iter()
        .filter(|member| self.creatures.types.get(&EntityName::new(member)).is_none())
        .map(|member| format!("squad member [{member}] has no entity that is a creature, so it does nothing")),
    );

    lines
  }

  /// Returns every condition of a rule, with the rule's name.
  fn list_rule_conditions(rules: &RuleDefinitions) -> impl Iterator<Item = (&str, &Condition)> {
    rules
      .iter()
      .filter_map(|(_, rule)| Some((rule.name.as_str(), rule.condition.as_ref()?)))
  }

  /// Returns every condition of a transition, with the name of its state machine.
  fn list_transition_conditions(state_machines: &StateMachineDefinitions) -> impl Iterator<Item = (&str, &Condition)> {
    state_machines.iter().flat_map(|(_, state_machine)| {
      state_machine
        .transitions
        .iter()
        .filter_map(|transition| Some((state_machine.name.as_str(), transition.condition.as_ref()?)))
    })
  }

  /// Lists every kind of definition that the game reads, for the loaders and the docs: those of a tree, its levels and
  /// its sounds, and the scenarios beside it.
  pub fn list_kinds() -> DefinitionKinds {
    DefinitionKinds::default()
      .with::<EntityDefinition>()
      .with::<EquipTypeDefinition>()
      .with::<SlotDefinition>()
      .with::<InputActionDefinition>()
      .with::<ItemDefinition>()
      .with::<WeaponDefinition>()
      .with::<AmmoDefinition>()
      .with::<WeaponAttachmentDefinition>()
      .with::<WeaponHudDefinition>()
      .with::<ExplosionDefinition>()
      .with::<ProjectileDefinition>()
      .with::<BodyZoneDefinition>()
      .with::<ArmorDefinition>()
      .with::<DamageTypeDefinition>()
      .with::<EffectDefinition>()
      .with::<CreatureDefinition>()
      .with::<CreatureHealthDefinition>()
      .with::<HitImmunities>()
      .with::<CreatureVisualDefinition>()
      .with::<CreatureBodyDefinition>()
      .with::<CreaturePerceptionDefinition>()
      .with::<CreatureStaggerDefinition>()
      .with::<CreatureAttackDefinition>()
      .with::<CreatureLocomotionDefinition>()
      .with::<CreatureInventoryDefinition>()
      .with::<LoadoutDefinition>()
      .with::<LootCountsDefinition>()
      .with::<DifficultyDefinition>()
      .with::<FactDefinition>()
      .with::<EventDefinition>()
      .with::<StateMachineDefinition>()
      .with::<RuleDefinition>()
      .with::<NewGameDefinition>()
      .with::<LevelDefinition>()
      .with::<PlacementDefinition>()
      .with::<PatrolDefinition>()
      .with::<ScenarioDefinition>()
      .with_schemas(&SoundSchemas::create())
      .with_schemas(&ModelSchemas::create())
  }

  /// Warns of a firearm without a weapon, of ammo without rounds and of worn armour without protection, and of an
  /// entity with any of them that is no such item.
  fn check_items(
    loader: &mut DefinitionLoader,
    entities: &GameEntities,
    items: &ItemDefinitions,
    weapons: &WeaponDefinitions,
    armors: &ArmorDefinitions,
    slots: &SlotDefinitions,
  ) {
    let mut warn = |entity: &EntityName, message: &str| {
      entities.push_warning(loader, entity, message);
    };

    for (entity, item) in items.iter() {
      if item.r#type == ItemType::Firearm && weapons.get(entity).is_none() {
        warn(entity, "is a firearm and names no weapon, so it does not fire");
      }

      if item.r#type == ItemType::Ammo && !weapons.get_ammo().contains_key(entity) {
        warn(entity, "is ammo and names no rounds, so no weapon takes it");
      }

      if item.r#type.is_armor() && armors.get(entity).is_none() {
        warn(
          entity,
          "is an outfit or helmet and names no armor, so it protects from nothing",
        );
      }
    }

    for (entity, weapon) in weapons.get_weapons() {
      let is_gun: bool = weapon.definition.gun.is_some();

      if !items
        .get(entity)
        .is_some_and(|item| !is_gun || item.r#type.has_weapon_state())
      {
        warn(entity, "names a gun and is no item with a magazine, so nobody uses it");
      }
    }

    for entity in weapons.get_ammo().keys() {
      if !items.get(entity).is_some_and(|item| item.r#type == ItemType::Ammo) {
        warn(entity, "names rounds and is no ammo, so nobody carries a box of them");
      }
    }

    for entity in armors.list_entities() {
      if !items.get(entity).is_some_and(|item| slots.is_wearable(item)) {
        warn(entity, "names an armor and is worn in no slot, so it protects nobody");
      }
    }
  }

  /// Warns of each entity that `conditions`, given with the names of their definitions `T`, count and that is no item.
  pub(crate) fn check_counts<'a, T: DefinitionType>(
    loader: &mut DefinitionLoader,
    items: &ItemDefinitions,
    conditions: impl Iterator<Item = (&'a str, &'a Condition)>,
  ) {
    for (name, condition) in conditions {
      for read in ConditionReads::of(condition).tracked {
        if let WorldRead::Items(entity) = read
          && items.get(&entity).is_none()
        {
          loader.push_warning::<T>(
            name,
            format!("counts '{entity}', an entity that is no item, so the count stays 0"),
          );
        }
      }
    }
  }
}
