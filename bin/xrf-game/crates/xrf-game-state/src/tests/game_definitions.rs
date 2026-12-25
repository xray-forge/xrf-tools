use xrf_definition_import::DefinitionImport;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_inventory::ItemUses;
use xrf_ltx::Ltx;

use crate::spawn::game_definitions::GameDefinitions;

/// A drug doing everything a consumable's section can say, and an item sharing a booster with it.
const SYSTEM: &str = "\
[panacea]
class = S_FOOD
eat_health = 0.1
eat_power = 0.1
eat_satiety = 0.1
eat_radiation = -0.1
eat_alcohol = 0.1
wounds_heal_perc = 0.1
max_uses = 3
remove_after_use = false
use_sound = interface\\inv_pills
boost_time = 5
boost_health_restore = 0.1
boost_power_restore = 0.1
boost_radiation_restore = 0.1
boost_bleeding_restore = 0.1
boost_max_weight = 10
boost_radiation_protection = 0.1
boost_telepat_protection = 0.1
boost_chemburn_protection = 0.1
boost_burn_immunity = 0.1
boost_shock_immunity = 0.1
boost_radiation_immunity = 0.1
boost_telepat_immunity = 0.1
boost_chemburn_immunity = 0.1
boost_explosion_immunity = 0.1
boost_strike_immunity = 0.1
boost_fire_wound_immunity = 0.1
boost_wound_immunity = 0.1

[well]
class = S_FOOD
max_uses = 255
boost_time = 5
boost_health_restore = 0.2
";

#[test]
fn reads_everything_an_import_writes_with_no_issue() {
  let import: DefinitionImport =
    DefinitionImport::read(&Ltx::read_from_str(SYSTEM).expect("the configs")).expect("imported");
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: import
      .files
      .into_iter()
      .map(|file| DefinitionSource {
        path: file.path,
        bytes: file.text.into_bytes(),
      })
      .collect(),
  }]);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let issues: Vec<String> = loader.finish().iter().map(ToString::to_string).collect();
  let usage = |name: &str| {
    definitions
      .items
      .get(name)
      .and_then(|item| item.usage.clone())
      .expect("a use")
  };
  let find = |name: &str| definitions.effects.find(name).expect("an effect");

  assert!(import.notes.is_empty() && issues.is_empty(), "{issues:?}");
  // One made at once, and one for each of X-Ray's 17 boosters.
  assert_eq!(usage("panacea").effects.len(), 18);
  assert_eq!(definitions.effects.len(), 19);
  assert_eq!(usage("well").uses, ItemUses::Unlimited);
  assert!(
    definitions
      .effects
      .is_same_stack(find("panacea_boost_health_restore"), find("well_boost_health_restore")),
    "a booster replaces another item's of its kind"
  );
}
