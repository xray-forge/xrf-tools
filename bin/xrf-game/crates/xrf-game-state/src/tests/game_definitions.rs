use xrf_game_config::{ConfigFile, ConfigIssue};
use xrf_game_definition::{
  DefinitionDocument, DefinitionDocumentation, DefinitionIssue, DefinitionLayer, DefinitionLoader, DefinitionSource,
};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::spawn::game_definitions::GameDefinitions;

/// Reads the definitions of `files` for the sections of `system`, answering each issue as it is shown.
fn read(files: Vec<DefinitionSource>, system: Option<&ConfigFile>) -> (GameDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer { files }]);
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
    "[boar]\nclass = SM_BOARW\n[crow]\nclass = AI_CROW\n[dog]\nclass = SM_DOG_S\n[medkit]\nclass = II_MEDKI\n",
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
  let some: &str = "[hit_immunities.thick]\n[creature.boar]\nimmunities = thick\n[creature.crow]\n";
  let (warning, issues) = define(some);
  let warning: ConfigIssue = warning.expect("a warning");

  assert_eq!(warning.section.as_deref(), Some("dog"));
  assert!(warning.message.contains("1 of the 3 creature sections"), "{warning}");
  assert_eq!(
    issues,
    ["creatures.ltx:2: warning: [creature.boar]: names immunities and no health, so nothing harms it"]
  );
  assert_eq!(define(&format!("{some}[creature.dog]\n")).0, None);
}

#[test]
fn fails_a_creature_naming_a_health_nothing_declares() {
  let (definitions, issues) = read(
    vec![DefinitionSource {
      path: String::from("creatures.ltx"),
      bytes: b"[creature.boar]\nhealth = boar\n".to_vec(),
    }],
    None,
  );

  assert!(definitions.creatures.healths.is_empty());
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].starts_with("creatures.ltx:2: "), "{issues:?}");
}

/// Reads `text` alone and holds that nothing is wrong with it but the fields left empty, returning their lines. A
/// definition may be told to do nothing yet, which its own header is warned of.
fn read_left_empty(path: &str, text: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from(path),
      bytes: text.as_bytes().to_vec(),
    }],
  }]);

  GameDefinitions::read(&mut loader, None);

  loader
    .finish()
    .iter()
    .filter(|issue| {
      !text.lines().enumerate().any(|(index, line)| {
        line.starts_with('[')
          && line.matches('.').count() == 1
          && issue.to_string().starts_with(&format!("{path}:{}: warning", index + 1))
      })
    })
    .map(|issue: &DefinitionIssue| {
      let line: Option<&str> = text
        .lines()
        .enumerate()
        .find(|(index, _)| issue.to_string().starts_with(&format!("{path}:{}: failure", index + 1)))
        .map(|(_, line)| line);

      line
        .filter(|line| line.ends_with(" ="))
        .map(String::from)
        .unwrap_or_else(|| panic!("{issue}"))
    })
    .collect()
}

/// A template goes stale in no field: what it writes and what it only offers are all read by the game.
#[test]
fn reads_every_field_the_template_of_each_kind_writes() {
  let documents: Vec<DefinitionDocument> = DefinitionDocumentation::write("", &GameDefinitions::list_kinds());
  let templates: Vec<&DefinitionDocument> = documents
    .iter()
    .filter(|document| document.path.starts_with("templates/"))
    .collect();

  assert_eq!(templates.len(), 14);

  for DefinitionDocument { path, text } in templates {
    let required: Vec<&str> = text
      .lines()
      .filter(|line| !line.starts_with(';') && line.ends_with(" ="))
      .collect();
    let offered: String = text
      .lines()
      .map(|line| {
        let field: &str = line.trim_start_matches("; ");

        match field.split_once(" =") {
          Some((name, _)) if !name.contains(' ') => format!("{field}\n"),
          _ => format!("{line}\n"),
        }
      })
      .collect();

    assert_eq!(read_left_empty(path, text), required, "{path}");
    read_left_empty(path, &offered);
  }
}
