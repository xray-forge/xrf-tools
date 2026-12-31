use std::sync::Arc;

use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_script::GameActionCommand;
use xrf_game_state::fixtures::combat_fixtures::{
  RIFLE_DEFINITIONS, RIFLE_HUD, read_weapon_configs, set_health, set_inventory,
};
use xrf_game_state::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use xrf_game_state::fixtures::fixture_states::world_command;
use xrf_game_state::{GameCommand, GameDefinitions, GameStaticData, GameWorldCommand};

/// Gear of a crowd whose every creature has health, wears armour and artefacts, and carries a pack, and the rifle that
/// an armed one holds too.
pub(crate) struct CrowdGear;

impl CrowdGear {
  /// Items of a creature that it wears: the vest, the helmet and both charms.
  pub(crate) const WORN: usize = 4;

  /// The crowd's creatures, slots and items, whose modifiers leave the crowd at full health and without radiation.
  const DEFINITIONS: &'static str = "\
[entity.stalker]
creature = stalker
inventory = stalker

[creature.stalker]
type = stalker
health = stalker

[creature_health.stalker]

[creature_inventory.stalker]
max_weight = 50
slots.outfit = 1
slots.helmet = 1
slots.belt = 0
slots.rifle = 1

[equip_type.outfit]
[equip_type.helmet]
[equip_type.artefact]
[equip_type.rifle]

[slot.outfit]
order = 10
takes = outfit
fills_from = outfit
worn_share = condition

[slot.helmet]
order = 20
takes = helmet
fills_from = helmet
worn_share = condition

[slot.belt]
order = 30
takes = artefact
fills_from = artefact
worn_share = full

[slot.rifle]
order = 40
takes = rifle
fills_from = rifle
is_drawn = true

[entity.vest]
item = vest
armor = vest

[item.vest]
type = outfit
weight = 5
cost = 1
equip_types = outfit
grants.belt = 2
gear.modifiers.1 = { attribute = carry_weight, magnitude = 10 }
gear.modifiers.2 = { attribute = health_restore, magnitude = 0.001 }

[armor.vest]
bullets.hit_fraction = 0.4

[entity.helmet]
item = helmet
armor = helmet

[item.helmet]
type = helmet
weight = 1
cost = 1
equip_types = helmet

[armor.helmet]
bullets.hit_fraction = 0.4

[entity.charm]
item = charm

[item.charm]
type = artefact
weight = 1
cost = 1
equip_types = artefact
gear.modifiers.1 = { attribute = health_restore, magnitude = 0.001 }
gear.modifiers.2 = { attribute = radiation_gain, magnitude = -0.001 }

[entity.plate]
item = plate

[item.plate]
type = miscellaneous
weight = 2
cost = 1

[entity.ration]
item = ration

[item.ration]
type = miscellaneous
weight = 0.5
cost = 1

[loadout.crowd]
items.vest = { item = vest }
items.helmet = { item = helmet }
items.charm = { item = charm, count = 2 }
items.plate = { item = plate }
items.ration = { item = ration, count = 15 }
";

  /// Gives `configs` the crowd's creatures, slots, items and rifle.
  pub(crate) fn set_configs(configs: &mut GameStaticData) {
    // The rifle of the fixtures fits no slot.
    let rifle: String = RIFLE_DEFINITIONS.replace("type = firearm\n", "type = firearm\nequip_types = rifle\n");
    let definitions: GameDefinitions =
      read_definitions(&format!("{DAMAGE_TYPES}{}{rifle}{RIFLE_HUD}", Self::DEFINITIONS));

    set_health(configs, &definitions);
    set_inventory(configs, &definitions);
    // The names of definitions, which a command's parameters are checked against, come with the facts.
    configs.facts = Arc::clone(&definitions.facts);
    configs.weapons = Arc::new(read_weapon_configs(RIFLE_DEFINITIONS));
  }

  /// Returns the command that gives `creature` a rifle, empty and without rounds for it.
  pub(crate) fn give_rifle(creature: ObjectId) -> GameCommand {
    world_command(GameWorldCommand::Give {
      owner: creature.get_raw(),
      entity: EntityName::new("wpn_ak74"),
    })
  }

  /// Returns the command that gives `creature` its gear and its pack.
  pub(crate) fn give(creature: ObjectId) -> GameCommand {
    world_command(GameWorldCommand::RunAction(
      GameActionCommand::new("give_loadout", Some(creature.get_raw()))
        .with_parameter("loadout", "crowd")
        .with_parameter("is_replacing", "true"),
    ))
  }
}
