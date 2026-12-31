use xrf_game_inventory::{LoadoutChoice, LoadoutItem};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_state::fixtures::combat_fixtures::{set_health, set_inventory};
use xrf_game_state::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use xrf_game_state::fixtures::fixture_states::world_command;
use xrf_game_state::{GameCommand, GameDefinitions, GameLoadoutCommand, GameStaticData, GameWorldCommand};

/// Gear of a crowd whose every creature has health, wears armour and artefacts, and carries a pack.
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

[equip_type.outfit]
[equip_type.helmet]
[equip_type.artefact]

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
";

  /// Gives `configs` the crowd's creatures, slots and items.
  pub(crate) fn set_configs(configs: &mut GameStaticData) {
    let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{}", Self::DEFINITIONS));

    set_health(configs, &definitions);
    set_inventory(configs, &definitions);
  }

  /// Returns the command that gives `creature` its gear and its pack.
  pub(crate) fn give(creature: ObjectId) -> GameCommand {
    let item = |entity: &str, count: u32| LoadoutItem {
      entity: EntityName::new(entity),
      count,
    };

    world_command(GameWorldCommand::GiveLoadout(GameLoadoutCommand {
      owner: creature.get_raw(),
      loadout: LoadoutChoice::Items(vec![
        item("vest", 1),
        item("helmet", 1),
        item("charm", 2),
        item("plate", 1),
        item("ration", 15),
      ]),
      is_replacing: true,
    }))
  }
}
