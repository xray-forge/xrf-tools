//! Bases of the attributes, and the carry limit the inventory model follows.

use xrf_game_attributes::{AttributeAggregate, AttributeId, AttributeName, CreatureAttributes};
use xrf_game_loop::LoopModelRead;

use crate::fixtures::combat_fixtures::armed_state;
use crate::fixtures::fixture_states::player_id;
use crate::model::game_model_key::GameModelKey;
use crate::model::inventory::game_inventory_model_read::GameInventoryModelRead;
use crate::state::game_state::GameState;

#[test]
fn answers_each_configured_base_from_the_system_that_reads_it() {
  let game: GameState = armed_state();
  let find = |name: &str| {
    let attribute: AttributeId = game
      .static_data
      .attributes
      .resolve(&AttributeName::new(name))
      .expect("a declared attribute");

    game.find_attribute_base(player_id(), attribute)
  };

  assert_eq!(find("carry_weight"), Some(35.0));
  assert_eq!(find("power_restore"), Some(game.static_data.stamina.satiety_restore));
  assert!(find("health_restore").is_some());
  assert!(find("immunity_radiation").is_some());
  assert_eq!(find("protection_radiation"), Some(0.0), "nobody has any of itself");
  assert_eq!(find("protection_cut"), Some(0.0), "of any type");
  assert_eq!(find("radiation_gain"), Some(0.0));
  assert_eq!(find("satiety_restore"), Some(0.0));
  assert_eq!(find("satiety"), Some(1.0));
  assert_eq!(find("health"), None, "health keeps it");
}

#[test]
fn a_factor_on_the_carry_weight_moves_the_inventory_models_key_with_the_limit_it_shows() {
  let mut game: GameState = armed_state();
  let read: GameInventoryModelRead = GameInventoryModelRead { owner: player_id() };
  let before: GameModelKey = read.find_key(&game);
  let mut row: CreatureAttributes = CreatureAttributes::default();

  row.set_aggregates(vec![AttributeAggregate {
    attribute: AttributeId::CARRY_WEIGHT,
    add: 0.0,
    multiply: 0.5,
  }]);
  game.world.stores.attributes.insert(player_id(), row, 0);

  assert_eq!(game.get_load(player_id()).max_carry, 17.5);
  assert!(read.find_key(&game) != before);
}
