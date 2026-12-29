use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_behaviour::{CreatureAttackDefinition, CreaturePerceptionDefinition, CreatureStaggerDefinition};
use xrf_game_collision::CreatureBodyDefinition;
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_contract::ItemType;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_effects::{EffectDefinition, EffectDefinitions};
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_health::{ArmorDefinition, ArmorDefinitions, CreatureHealthDefinition, HitImmunities};
use xrf_game_inventory::{CreatureInventoryDefinition, ItemDefinition, ItemDefinitions, LoadoutDefinition};
use xrf_game_navigation::CreatureLocomotionDefinition;
use xrf_game_script::{
  ConditionReads, EventChecks, EventDefinition, EventDefinitions, RuleDefinition, RuleDefinitions,
  StateMachineDefinition, StateMachineDefinitions, WorldRead,
};
use xrf_game_weapons::{AmmoDefinition, WeaponDefinition, WeaponDefinitions, WeaponHudDefinition};
use xrf_text::EditDistance;

use crate::spawn::creature_definition::CreatureDefinition;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_creatures::GameCreatures;
use crate::spawn::new_game::new_game_definition::NewGameDefinition;
use crate::spawn::new_game::new_game_definitions::NewGameDefinitions;

/// Definitions of a tree, one field per kind.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Shared between every started game and the screens that list items.
  pub items: Arc<ItemDefinitions>,
  pub weapons: Arc<WeaponDefinitions>,
  pub armors: Arc<ArmorDefinitions>,
  pub creatures: GameCreatures,
  pub entities: Arc<GameEntities>,
  pub facts: Arc<FactDefinitions>,
  pub events: Arc<EventDefinitions>,
  pub state_machines: Arc<StateMachineDefinitions>,
  pub rules: Arc<RuleDefinitions>,
  pub new_games: NewGameDefinitions,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, made for [`Self::list_kinds`], which keeps the issues.
  ///
  /// `system` is the tree's resolved `system.ltx`, which names the sections objects are made from; `None` when it does
  /// not resolve.
  pub fn read(loader: &mut DefinitionLoader, system: Option<&ConfigFile>) -> Self {
    let sections: SectionNames = SectionNames::of_system(system);
    let weapons: WeaponDefinitions = WeaponDefinitions::read(loader, &sections);
    let mut items: ItemDefinitions = ItemDefinitions::read(loader, &sections);

    for (section, weapon) in weapons.get_weapons() {
      items = items.with_ammo_classes(section, weapon.ammo_classes.clone());
    }

    if let Some(system) = system {
      items = items.with_classes(system);
    }

    let armors: ArmorDefinitions = ArmorDefinitions::read(loader, &sections);
    let effects: EffectDefinitions = EffectDefinitions::read(loader, &AttributeRegistry::default());
    let creatures: GameCreatures = GameCreatures::read(loader, &sections);
    let entities: GameEntities = GameEntities::read(loader, &sections);
    // Read after those, as a fact may name a definition of any of them.
    let facts: FactDefinitions = FactDefinitions::read(loader);
    let events: EventDefinitions = EventDefinitions::read(loader, &facts);
    // Read last, as both name facts, events and what they may name, and a rule asks for states of state machines.
    let state_machines: StateMachineDefinitions = StateMachineDefinitions::read(loader, &facts, &events);
    let rules: RuleDefinitions = RuleDefinitions::read(loader, &facts, &events, &state_machines);

    let new_games: NewGameDefinitions = NewGameDefinitions::read(loader, &sections, &creatures.types, &facts);

    state_machines.check_started(loader, &rules);
    EventChecks {
      events: &events,
      rules: &rules,
      state_machines: &state_machines,
    }
    .check(loader);

    // After a failure what is missing may be what was refused.
    if !loader.has_failures() {
      Self::check_weapons(loader, &items, &weapons);
      Self::check_armors(loader, &items, &armors);
    }

    Self {
      effects,
      items: Arc::new(items),
      weapons: Arc::new(weapons),
      armors: Arc::new(armors),
      creatures,
      entities: Arc::new(entities),
      facts: Arc::new(facts),
      events: Arc::new(events),
      state_machines: Arc::new(state_machines),
      rules: Arc::new(rules),
      new_games,
    }
  }

  /// Returns a line for each volume that a rule or a state machine names and that is not among `known`, the lowercase
  /// names of the spawn's.
  pub fn list_unknown_volumes(&self, known: &BTreeSet<String>) -> Vec<String> {
    let rules = self
      .rules
      .iter()
      .map(|(_, rule)| (format!("rule.{}", rule.name), rule.condition.as_ref()));
    let transitions = self.state_machines.iter().flat_map(|(_, state_machine)| {
      state_machine.transitions.iter().map(|transition| {
        (
          format!("state_machine.{}", state_machine.name),
          transition.condition.as_ref(),
        )
      })
    });

    rules
      .chain(transitions)
      .filter_map(|(name, condition)| Some((name, ConditionReads::of(condition?).tracked)))
      .flat_map(|(name, reads)| {
        reads.into_iter().filter_map(move |read| match read {
          WorldRead::Volume(volume) => Some((name.clone(), volume)),
          _ => None,
        })
      })
      .filter(|(_, volume)| !known.contains(volume.as_ref()))
      .map(
        |(name, volume)| match EditDistance::find_closest(&volume, known.iter().map(String::as_str)) {
          Some(closest) => {
            format!("[{name}] asks for the volume '{volume}', which no level has; did you mean '{closest}'?")
          }
          None => format!("[{name}] asks for the volume '{volume}', which no level has"),
        },
      )
      .collect()
  }

  /// Lists every kind [`Self::read`] reads, for its loader and for the docs.
  pub fn list_kinds() -> DefinitionKinds {
    DefinitionKinds::default()
      .with::<EntityDefinition>()
      .with::<ItemDefinition>()
      .with::<WeaponDefinition>()
      .with::<AmmoDefinition>()
      .with::<WeaponHudDefinition>()
      .with::<ArmorDefinition>()
      .with::<EffectDefinition>()
      .with::<CreatureDefinition>()
      .with::<CreatureHealthDefinition>()
      .with::<HitImmunities>()
      .with::<CreatureBodyDefinition>()
      .with::<CreaturePerceptionDefinition>()
      .with::<CreatureStaggerDefinition>()
      .with::<CreatureAttackDefinition>()
      .with::<CreatureLocomotionDefinition>()
      .with::<CreatureInventoryDefinition>()
      .with::<LoadoutDefinition>()
      .with::<FactDefinition>()
      .with::<EventDefinition>()
      .with::<StateMachineDefinition>()
      .with::<RuleDefinition>()
      .with::<NewGameDefinition>()
  }

  /// Warns of a firearm without a weapon definition, and of a weapon definition without an item.
  fn check_weapons(loader: &mut DefinitionLoader, items: &ItemDefinitions, weapons: &WeaponDefinitions) {
    for (section, item) in items.iter() {
      if item.r#type == ItemType::Firearm && weapons.get(section).is_none() {
        loader.push_warning::<ItemDefinition>(
          &SectionNames::get_name(section),
          "is a firearm with no weapon definition, so it does not fire",
        );
      }
    }

    for section in weapons.get_weapons().keys() {
      if items.get(section).is_none() {
        loader.push_warning::<WeaponDefinition>(
          &SectionNames::get_name(section),
          "is no item's, so nothing in the game fires by it",
        );
      }
    }
  }

  /// Warns of an outfit or helmet without an armor definition, and of an armor definition without one.
  fn check_armors(loader: &mut DefinitionLoader, items: &ItemDefinitions, armors: &ArmorDefinitions) {
    let is_worn = |item: &ItemDefinition| item.r#type.is_armor();

    for (section, item) in items.iter() {
      if is_worn(item) && armors.get(section).is_none() {
        loader.push_warning::<ItemDefinition>(
          &SectionNames::get_name(section),
          "is an outfit or helmet with no armor definition, so it protects from nothing",
        );
      }
    }

    for section in armors.list_sections() {
      if !items.get(section).is_some_and(is_worn) {
        loader.push_warning::<ArmorDefinition>(
          &SectionNames::get_name(section),
          "is no outfit's or helmet's, so nothing in the game is protected by it",
        );
      }
    }
  }
}
