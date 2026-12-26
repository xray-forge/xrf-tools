//! The damage model the state answers of a creature: what weighs its hits,
//! in the outfit and helmet its inventory has it wear.

use xrf_game_health::{CreatureDamageModel, HealthConfigs, RankImmunity};
use xrf_game_inventory::{InventoryConfig, InventoryMut, ItemPlace};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::fixtures::combat_fixtures::{STALKER_DEFINITIONS, armed_state};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{edit_inventory, player_id, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// An outfit for the stalker every fixture creature is.
const DEFINITIONS: &str = "\
[item.vest_outfit]
class = E_STLK
weight = 0
cost = 0
slot = 7

[armor.vest_outfit]
bullets.hit_fraction = 0.4
";

const OUTFIT: &str = "vest_outfit";

#[test]
fn weighs_a_creatures_hits_by_the_outfit_it_wears_and_never_by_one_it_carries() {
  let mut game: GameState = armed_state();
  let player: ObjectId = player_id();
  let definitions: GameDefinitions = read_definitions(&format!("{STALKER_DEFINITIONS}{DEFINITIONS}"));
  let configs: &mut GameStaticData = static_data_mut(&mut game);

  configs.health = HealthConfigs::new(
    definitions.creatures.healths,
    RankImmunity::default(),
    definitions.armors,
  );
  configs.items = definitions.items;

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);
  let outfit: ObjectId = inventory.give(objects, player, OUTFIT).expect("given to the ruck");
  let list_armors = |game: &GameState| -> Vec<ObjectId> {
    let model: CreatureDamageModel<'_> = game.get_damage_model(player).expect("a creature");

    model.armors.iter().map(|armor| armor.item).collect()
  };

  assert!(list_armors(&game).is_empty());

  let (mut inventory, objects): (InventoryMut<'_>, &mut ObjectRegistry) = edit_inventory(&mut game);

  inventory
    .move_to(objects, player, outfit, ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT))
    .expect("put on");

  assert_eq!(list_armors(&game), [outfit]);
  assert!(game.get_damage_model(outfit).is_none(), "an outfit is no creature");
}
