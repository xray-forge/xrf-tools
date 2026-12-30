//! Damage types of a tree's definitions: their order, how each pushes, and what a load refuses.

use xrf_game_contract::DamageTypes;
use xrf_game_definition::DefinitionLoader;
use xrf_game_movement::{BlowPush, HitPush};

use crate::damage::damage_type_definitions::DamageTypeDefinitions;
use crate::fixtures::definition_fixtures::{create_loader, read_definitions};
use crate::spawn::game_definitions::GameDefinitions;

fn list_issues(definitions: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = create_loader(definitions);

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn numbers_types_by_their_order_then_their_name_and_reads_the_speeds_of_each_push() {
  let definitions: GameDefinitions = read_definitions(
    "[damage_type.bullet]\norder = 70\narmor = plates\npush.rule = none\n\
     [damage_type.my_mod.frost]\norder = 10\narmor = flat\npush.rule = none\n\
     [damage_type.cut]\norder = 10\narmor = flat\n\
     push = { rule = blow, player_shove = 0.5, creature_shove = 2, knockdown = 3 }\n",
  );
  let damage_types: &DamageTypeDefinitions = &definitions.damage_types;
  let names: &DamageTypes = damage_types.get_names();

  assert_eq!(
    names.iter().map(|(_, name)| name).collect::<Vec<&str>>(),
    ["cut", "my_mod.frost", "bullet"]
  );
  assert_eq!(names.find("lost"), None);

  for (id, name) in names.iter() {
    assert_eq!(names.find(name), Some(id));
    assert_eq!(names.get_name(id), Some(name));
  }

  let push_of = |name: &str| {
    names
      .find(name)
      .and_then(|id| damage_types.get(id))
      .map(|damage_type| damage_type.push)
  };

  assert_eq!(
    push_of("cut"),
    Some(HitPush::Blow(BlowPush {
      player_shove: 0.5,
      creature_shove: 2.0,
      knockdown: 3.0,
    }))
  );
  assert_eq!(push_of("bullet"), Some(HitPush::None));
}

#[test]
fn refuses_a_type_that_fills_what_no_creature_holds_or_lacks_a_speed_of_its_push() {
  assert_eq!(
    list_issues(
      "[damage_type.fear]\norder = 1\narmor = none\nfills = health\npush.rule = none\n\
       [damage_type.fumes]\norder = 2\narmor = none\nfills = radiation\npush.rule = none\npush.shove = 1\n\
       [damage_type.gust]\norder = 3\narmor = none\npush.rule = blast\n",
    ),
    [
      "definitions.ltx:4: failure: [damage_type.fear] fills: is 'health', which a hit cannot add to: it adds to \
       'satiety', 'radiation' or 'alcohol'",
      "definitions.ltx:11: warning: [damage_type.fumes] push.shove: nothing reads it",
      "definitions.ltx:15: failure: [damage_type.gust] push.shove: is missing",
    ]
  );
}
