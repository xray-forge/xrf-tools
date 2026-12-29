use xrf_collections::BTreeSet;
use xrf_game_config::{ConfigFile, ConfigIssue};
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::spawn::game_definitions::GameDefinitions;

fn read(files: Vec<DefinitionSource>, system: Option<&ConfigFile>) -> (GameDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(GameDefinitions::list_kinds(), &[DefinitionLayer { files }]);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

#[test]
fn warns_of_a_firearm_with_no_fire_and_of_a_weapon_no_item_is() {
  let (_, issues) = read(
    vec![DefinitionSource {
      path: String::from("weapons.ltx"),
      bytes: format!("[item.wpn_ak47]\nclass = WP_AK74\nweight = 3\ncost = 1\n\n{RIFLE_DEFINITIONS}{RIFLE_HUD}")
        .into_bytes(),
    }],
    None,
  );

  assert_eq!(
    issues,
    [
      "weapons.ltx:1: warning: [item.wpn_ak47]: is a firearm with no weapon definition, so it does not fire",
      "weapons.ltx:6: warning: [weapon.wpn_ak74]: is no item's, so nothing in the game fires by it",
    ]
  );
}

#[test]
fn warns_of_an_outfit_with_no_armour_and_of_armour_no_outfit_is() {
  let (_, issues) = read(
    vec![DefinitionSource {
      path: String::from("outfits.ltx"),
      bytes: b"[item.vest]\nclass = E_STLK\nweight = 3\ncost = 1\nslot = 7\n[armor.coat]\nbullets.hit_fraction = 1\n"
        .to_vec(),
    }],
    None,
  );

  assert_eq!(
    issues,
    [
      "outfits.ltx:1: warning: [item.vest]: is an outfit or helmet with no armor definition, so it protects from nothing",
      "outfits.ltx:6: warning: [armor.coat]: is no outfit's or helmet's, so nothing in the game is protected by it",
    ]
  );
}

#[test]
fn warns_of_a_creature_section_nothing_defines_and_of_immunities_with_no_health() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[boar]\nclass = SM_BOARW\n[crow]\nclass = AI_CROW\n[dog]\nclass = SM_DOG_S\n[barman]\nclass = AI_TRD_S\n[medkit]\nclass = II_MEDKI\n",
  )
  .expect("the configs");
  let define = |text: &str| -> (Option<ConfigIssue>, Vec<String>) {
    let (definitions, issues) = read(
      vec![DefinitionSource {
        path: String::from("creatures.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
      Some(&system),
    );

    (definitions.creatures.check_sections(&system), issues)
  };
  let some: &str =
    "[hit_immunities.thick]\n[creature.boar]\ntype = monster\nimmunities = thick\n[creature.crow]\ntype = critter\n";
  let (warning, issues) = define(some);
  let warning: ConfigIssue = warning.expect("a warning");

  assert_eq!(warning.section.as_deref(), Some("dog"));
  assert!(warning.message.contains("2 of the 4 creature sections"), "{warning}");
  assert_eq!(
    issues,
    ["creatures.ltx:2: warning: [creature.boar]: names immunities and no health, so nothing harms it"]
  );
  assert_eq!(
    define(&format!(
      "{some}[creature.dog]\ntype = monster\n[creature.barman]\ntype = stalker\n"
    ))
    .0,
    None
  );
}

#[test]
fn warns_of_a_player_without_an_inventory() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", "[actor]\nclass = S_ACTOR\n").expect("the configs");
  let check = |text: &str| -> Option<ConfigIssue> {
    let (definitions, issues) = read(
      vec![DefinitionSource {
        path: String::from("creatures.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
      Some(&system),
    );

    assert_eq!(issues, Vec::<String>::new());

    definitions.creatures.check_player(&system)
  };

  assert_eq!(
    check("[creature.actor]\ntype = actor\n").and_then(|issue| issue.section),
    Some(String::from("actor"))
  );
  assert_eq!(
    check("[creature_inventory.actor]\nmax_weight = 50\n[creature.actor]\ntype = actor\ninventory = actor\n"),
    None
  );
}

#[test]
fn fails_a_creature_naming_a_health_nothing_declares() {
  let (definitions, issues) = read(
    vec![DefinitionSource {
      path: String::from("creatures.ltx"),
      bytes: b"[creature.boar]\ntype = monster\nhealth = boar\n".to_vec(),
    }],
    None,
  );

  assert!(definitions.creatures.healths.is_empty());
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].starts_with("creatures.ltx:3: "), "{issues:?}");
}

#[test]
fn tells_of_each_volume_that_no_level_has_with_the_closest_name() {
  let definitions: GameDefinitions = read_definitions(
    "\
[fact.seen]

[rule.seen]
if = in_volume(actor, Zat_Yard) or in_volume(actor, zat_yrad)
do.1 = { action = set_fact, fact = seen }

[state_machine.quest]
initial = open
autostart = true
states.open.transitions.done = { if = in_volume(actor, qqqqqqqqqqqq), to = done }
states.done.final = true
",
  );

  assert_eq!(
    definitions.list_unknown_volumes(&BTreeSet::from([String::from("zat_yard")])),
    [
      "[rule.seen] asks for the volume 'zat_yrad', which no level has; did you mean 'zat_yard'?",
      "[state_machine.quest] asks for the volume 'qqqqqqqqqqqq', which no level has",
    ]
  );
}
