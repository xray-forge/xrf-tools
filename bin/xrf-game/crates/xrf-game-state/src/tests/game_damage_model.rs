//! A creature's damage model includes the armour it wears.

use xrf_game_health::CreatureDamageModel;
use xrf_game_inventory::{InventoryMut, ItemPlace};
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::fixtures::combat_fixtures::{STALKER_DEFINITIONS, armed_state, set_health};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{edit_inventory, player_id, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

const DEFINITIONS: &str = "\
[equip_type.outfit]

[slot.outfit]
order = 10
takes = outfit
worn_share = full

[entity.vest_outfit]
item = vest_outfit
armor = vest_outfit

[item.vest_outfit]
type = miscellaneous
weight = 0
cost = 0
equip_types = outfit

[armor.vest_outfit]
bullets.hit_fraction = 0.4
";

const OUTFIT: &str = "vest_outfit";

#[test]
fn weighs_a_creatures_hits_by_armor_of_any_item_it_wears_and_never_by_one_it_carries() {
  let mut game: GameState = armed_state();
  let player: ObjectId = player_id();
  let definitions: GameDefinitions = read_definitions(&format!("{STALKER_DEFINITIONS}{DEFINITIONS}"));
  let configs: &mut GameStaticData = static_data_mut(&mut game);

  set_health(configs, &definitions);
  configs.items = definitions.items;

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);
  let outfit: ObjectId = inventory
    .give(objects, player, &EntityName::new(OUTFIT))
    .expect("given and put on");
  let list_armors = |game: &GameState| -> Vec<ObjectId> {
    let model: CreatureDamageModel<'_> = game.get_damage_model(player).expect("a creature");

    model.armors.iter().map(|armor| armor.item).collect()
  };

  assert_eq!(list_armors(&game), [outfit]);
  assert!(game.get_damage_model(outfit).is_none(), "an outfit is no creature");

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);

  inventory
    .move_to(objects, player, outfit, ItemPlace::Pack)
    .expect("taken off");

  assert!(list_armors(&game).is_empty());
}
