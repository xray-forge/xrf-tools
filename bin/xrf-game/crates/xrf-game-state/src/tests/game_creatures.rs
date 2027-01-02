//! Stalkers made in play get a character, its visual and supplies and a PDA; monsters get health, a visual and their
//! loadout. A loadout may also be given in play.

use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::ItemType;
use xrf_game_definition::DefinitionReferenceMap;
use xrf_game_inventory::{
  CreatureInventories, CreatureInventoryDefinition, InventoryError, InventoryMut, ItemDefinition, ItemDefinitions,
  Loadouts, SupplyItem, SupplyList,
};
use xrf_game_loop::LoopState;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry, ObjectVisual};
use xrf_game_script::GameActionError;
use xrf_game_simulation::SimulationCreature;
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{self, LEVEL, player_id, record, run_action, state, static_data_mut};
use crate::script::game_creature_spawner::GameCreatureSpawner;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_error::GameError;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

const CHARACTERS: &str = r#"<xml>
  <specific_character id="sim_novice">
    <class>novice</class><visual>actors\novice</visual><rank>10</rank><reputation>0</reputation>
    <supplies>[spawn] \n medkit = 2</supplies>
  </specific_character>
</xml>"#;

const PROFILES: &str = r#"<xml><character id="stalker_novice"><class>novice</class></character></xml>"#;

fn game() -> GameState {
  let mut game: GameState = state();

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.characters = fixture_states::characters(CHARACTERS, PROFILES);
  configs.items = Arc::new(ItemDefinitions::new(
    [
      (
        EntityName::new("device_pda"),
        ItemDefinition::new(ItemType::Miscellaneous),
      ),
      (EntityName::new("medkit"), ItemDefinition::new(ItemType::Consumable)),
    ],
    &AttributeRegistry::default(),
  ));

  game
}

/// Offline, as a spawn command creates an object before completing it.
fn create(objects: &mut ObjectRegistry, entity: &str) -> ObjectId {
  objects
    .create(record(String::from(entity), entity, Vec3::ZERO), Some(*LEVEL))
    .expect("an id")
}

fn complete(game: &mut GameState, id: ObjectId, creature: &SimulationCreature) -> Vec<String> {
  let GameState {
    world,
    static_data,
    caches,
    hooks,
    ..
  } = game;
  let static_data: &GameStaticData = static_data;
  let mut spawner: GameCreatureSpawner<'_> = GameCreatureSpawner {
    static_data,
    character_hooks: &hooks.characters,
    custom_data: caches.custom_data_mut(),
    factions: &mut world.stores.factions,
    seed: world.random.get_seed(),
    tick: 0,
  };
  let mut inventory: InventoryMut<'_> = InventoryMut {
    config: &static_data.inventory,
    items: &static_data.items,
    stores: &mut world.stores.inventory,
    tick: 0,
  };

  spawner.complete_creature(&mut world.objects, &mut inventory, id, creature)
}

fn held(objects: &ObjectRegistry, owner: ObjectId) -> Vec<String> {
  objects
    .get_children(owner)
    .iter()
    .filter_map(|id| objects.get_records().get(*id))
    .map(|record| record.entity.to_string())
    .collect()
}

#[test]
fn makes_a_stalker_a_trader_of_its_profile_in_its_characters_visual_holding_its_supplies() {
  let mut game: GameState = game();
  let stalker: ObjectId = create(&mut game.world.objects, "stalker");
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("actors\\stalker_neutral"),
    profile: String::from("stalker_novice"),
  };

  assert_eq!(complete(&mut game, stalker, &creature), Vec::<String>::new());

  let objects: &ObjectRegistry = &game.world.objects;

  assert_eq!(
    objects.get_creatures().get(stalker).map(|creature| creature.health),
    Some(1.0)
  );
  assert_eq!(
    objects.get_traders().get(stalker).map(|trader| (
      trader.profile.as_str(),
      trader.character.as_deref(),
      trader.is_infinite_ammo
    )),
    Some(("stalker_novice", Some("sim_novice"), true)),
    "a stalker reloads from nothing"
  );
  // The character's visual replaces its entity's.
  assert_eq!(
    objects.get_visuals().get(stalker).map(|visual| &*visual.name),
    Some("actors\\novice")
  );
  assert_eq!(held(objects, stalker), ["device_pda", "medkit", "medkit"]);

  // Its items come online with it.
  let switched: Vec<ObjectId> = game.world.objects.bring_online(stalker, 0);

  assert_eq!(switched.len(), 4);
  assert!(
    game
      .world
      .objects
      .get_children(stalker)
      .iter()
      .all(|item| game.world.objects.is_online(*item))
  );
}

#[test]
fn makes_a_monster_alive_in_its_visual_and_nothing_more() {
  let mut game: GameState = game();
  let dog: ObjectId = create(&mut game.world.objects, "dog_weak");
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("monsters\\dog\\dog_weak"),
    profile: String::from("default"),
  };

  assert_eq!(complete(&mut game, dog, &creature), Vec::<String>::new());

  let objects: &ObjectRegistry = &game.world.objects;

  assert_eq!(
    objects.get_creatures().get(dog).map(|creature| creature.health),
    Some(1.0)
  );
  assert_eq!(
    objects.get_visuals().get(dog).map(|visual| &*visual.name),
    Some("monsters\\dog\\dog_weak")
  );
  assert!(objects.get_traders().get(dog).is_none());
  assert!(held(objects, dog).is_empty());
}

#[test]
fn makes_a_monster_with_its_loadout() {
  let mut game: GameState = game();
  let made = |entity: &str, probability: f32| SupplyItem {
    entity: EntityName::new(entity),
    count: 1,
    probability,
  };

  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.inventory.creatures = Arc::new(CreatureInventories::new([(
    EntityName::new("dog_weak"),
    Arc::new(CreatureInventoryDefinition {
      max_weight: 35.0,
      is_weight_limited: false,
      is_auto_wield: false,
      slots: DefinitionReferenceMap::new(),
    }),
  )]));
  configs.inventory.loadouts = Arc::new(Loadouts::new(
    [],
    [(
      EntityName::new("dog_weak"),
      Arc::new(SupplyList {
        items: vec![made("medkit", 1.0), made("device_pda", 0.0)],
        money: 40,
        ..SupplyList::default()
      }),
    )],
  ));

  let dog: ObjectId = create(&mut game.world.objects, "dog_weak");
  let stalker: ObjectId = create(&mut game.world.objects, "stalker");
  let creature: SimulationCreature = SimulationCreature {
    visual: None,
    profile: String::from("stalker_novice"),
  };

  assert_eq!(complete(&mut game, dog, &creature), Vec::<String>::new());
  assert_eq!(held(&game.world.objects, dog), ["medkit"], "a monster gets no PDA");
  assert_eq!(game.get_inventory().get_money(dog), 40);

  // A stalker without an inventory has a character and nothing to carry its supplies in.
  assert_eq!(complete(&mut game, stalker, &creature), Vec::<String>::new());
  assert!(held(&game.world.objects, stalker).is_empty());
}

#[test]
fn gives_a_loadout_in_play_beside_what_is_held_or_in_place_of_it() {
  let mut game: GameState = game();
  let definitions: GameDefinitions = read_definitions(
    "\
[entity.medkit]
item = medkit

[item.medkit]
type = consumable
weight = 1
cost = 1

[entity.device_pda]
item = device_pda

[item.device_pda]
type = miscellaneous
weight = 1
cost = 1

[loadout.medkits]
items.medkit = { item = medkit, count = 2 }

[loadout.devices]
items.device_pda = { item = device_pda, count = 2 }

[entity.ration]
item = ration

[item.ration]
type = consumable
weight = 1
cost = 1

[loadout.rations]
items.ration = { item = ration, count = 2 }
",
  );
  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.facts = Arc::clone(&definitions.facts);
  configs.inventory.loadouts = Arc::clone(&definitions.creatures.loadouts);

  let order = |loadout: &str, is_replacing: bool| {
    run_action(
      "give_loadout",
      Some(player_id()),
      &[("loadout", loadout), ("is_replacing", &is_replacing.to_string())],
    )
  };

  game.world.objects.bring_online(player_id(), 0);

  assert_eq!(game.apply(order("medkits", false)), Ok(()));
  assert_eq!(game.apply(order("devices", false)), Ok(()));
  assert_eq!(
    held(&game.world.objects, player_id()),
    ["medkit", "medkit", "device_pda", "device_pda"]
  );

  // Refused before anything held goes.
  assert_eq!(
    game.apply(order("rations", true)),
    Err(GameError::Action(GameActionError::Inventory(
      InventoryError::NoLoadoutItem
    )))
  );
  assert_eq!(held(&game.world.objects, player_id()).len(), 4);

  assert_eq!(game.apply(order("medkits", true)), Ok(()));
  assert_eq!(held(&game.world.objects, player_id()), ["medkit", "medkit"]);
}

#[test]
fn makes_a_stalker_whose_profile_no_list_declares_with_its_supplies_and_an_issue() {
  let mut game: GameState = game();
  let stalker: ObjectId = create(&mut game.world.objects, "stalker");
  let creature: SimulationCreature = SimulationCreature {
    visual: ObjectVisual::of_name("actors\\stalker_neutral"),
    profile: String::from("stalker_lost"),
  };
  let issues: Vec<String> = complete(&mut game, stalker, &creature);

  // Without a character there are no supplies, only the PDA every stalker gets.
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("stalker_lost"), "{issues:?}");
  assert_eq!(held(&game.world.objects, stalker), ["device_pda"]);
}

#[test]
fn makes_a_stalker_of_its_characters_faction_or_tells_why_not() {
  let make = |community: &str, factions: &str| -> (Option<String>, Vec<String>) {
    let mut game: GameState = game();
    let stalker: ObjectId = create(&mut game.world.objects, "stalker");
    let configs: &mut GameStaticData = static_data_mut(&mut game);

    configs.characters = fixture_states::characters(
      &CHARACTERS.replace("<class>", &format!("<community>{community}</community><class>")),
      PROFILES,
    );
    configs.relations = read_definitions(&format!(
      "[relation_scale.faction]\nlevels.neutral.attitude = neutral\n{factions}"
    ))
    .relations;

    let creature: SimulationCreature = SimulationCreature {
      visual: None,
      profile: String::from("stalker_novice"),
    };
    let issues: Vec<String> = complete(&mut game, stalker, &creature);

    (game.get_relations().get_faction_name(stalker).map(String::from), issues)
  };

  assert_eq!(
    make("dolg", "[faction.dolg]\n"),
    (Some(String::from("dolg")), Vec::new())
  );
  assert_eq!(
    make("My.Gang", "[faction.my_gang]\n"),
    (Some(String::from("my_gang")), Vec::new())
  );
  assert_eq!(
    make("dolg", "[faction.army]\n"),
    (
      None,
      vec![String::from(
        "its character is of 'dolg' and it gets no faction: nothing declares [faction.dolg]"
      )]
    )
  );
}
