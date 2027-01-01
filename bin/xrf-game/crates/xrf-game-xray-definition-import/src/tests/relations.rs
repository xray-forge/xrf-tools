//! Who is friend or foe: X-Ray's communities and monster communities as factions and species.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_relations::RelationDefinitions;
use xrf_game_state::GameDefinitions;

use crate::import::config_reader::ConfigReader;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;
use crate::relation::relation_import::RelationImport;

const LEVELS: &str = "attitude_neutal_threshold = -999\nattitude_friend_threshold = 999\n";

fn import(system: &str) -> XrayDefinitionImport {
  XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", system).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported")
}

fn find(import: &XrayDefinitionImport, path: &str) -> Option<String> {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
}

fn list_notes(import: &XrayDefinitionImport) -> Vec<String> {
  import.notes.iter().map(ToString::to_string).collect()
}

#[test]
fn writes_factions_with_their_levels_and_as_few_numbers_as_give_the_whole_table() {
  // The cult and the undead hate all but the scientists, and all hate them. The scientists mind nobody.
  let import: XrayDefinitionImport = import(&format!(
    "[game_relations]\n{LEVELS}communities = actor, 0, Duty, 1, science, 2, freedom, 3, cult, 4, undead, 5\n\
     [communities_relations]\n\
     actor = 0, 0, 0, 0, -5000, -5000\n\
     Duty = 0, 1000, 0, -700, -5000, -5000\n\
     science = 0, 0, 0, 0, 0, 0\n\
     freedom = 0, -600, 0, 1000, -5000, -5000\n\
     cult = -5000, -5000, 0, -5000, 1000, 900\n\
     undead = -5000, -5000, 0, -5000, 900, 0\n"
  ));

  assert!(import.issues.is_empty(), "{:?}", import.issues);
  assert_eq!(list_notes(&import), [""; 0]);
  assert_eq!(
    find(&import, "game/factions.ltx").as_deref(),
    Some(
      "[relation_scale.faction]\nlevels.enemy.attitude = hostile\n\
       levels.neutral = { from = -999, attitude = neutral }\nlevels.friend = { from = 999, attitude = friendly }\n\n\
       [faction.actor]\n\n\
       [faction.duty]\nregards.duty = 1000\nregards.freedom = -700\n\n\
       [faction.science]\nothers = 0\n\n\
       [faction.freedom]\nregards.duty = -600\nregards.freedom = 1000\n\n\
       [faction.cult]\nothers = -5000\nfrom_others = -5000\nregards.science = 0\nregards.cult = 1000\n\
       regards.undead = 900\n\n\
       [faction.undead]\nothers = -5000\nfrom_others = -5000\nregards.science = 0\nregards.cult = 900\n"
    )
  );
  assert_eq!(find(&import, "game/species.ltx"), None);
}

#[test]
fn writes_species_with_the_levels_of_xrays_code() {
  let import: XrayDefinitionImport = import(
    "[monster_communities]\ncommunities = human, 255, boar, 40, flesh, 42, rat, 55\n\
     [monster_relations]\n\
     human = 1, -1, -1, 0\n\
     boar = -2, 1, 1, 0\n\
     flesh = -2, 1, 1, 0\n\
     rat = -1, 0, 0, 1\n",
  );

  assert!(import.issues.is_empty(), "{:?}", import.issues);
  assert_eq!(list_notes(&import), [""; 0]);
  assert_eq!(
    find(&import, "game/species.ltx").as_deref(),
    Some(
      "[relation_scale.species]\nlevels.worst_enemy.attitude = hostile\n\
       levels.enemy = { from = -1, attitude = hostile }\nlevels.neutral = { from = 0, attitude = neutral }\n\
       levels.friend = { from = 1, attitude = friendly }\n\n\
       [species.human]\nfrom_others = -2\nregards.human = 1\nregards.boar = -1\nregards.flesh = -1\n\n\
       [species.boar]\nregards.boar = 1\nregards.flesh = 1\n\n\
       [species.flesh]\nregards.boar = 1\nregards.flesh = 1\n\n\
       [species.rat]\nregards.human = -1\nregards.rat = 1\n"
    )
  );
  assert_eq!(find(&import, "game/factions.ltx"), None);
}

#[test]
fn notes_what_is_wrong_in_a_table_and_reads_it_as_xray_does() {
  let import: XrayDefinitionImport = import(&format!(
    "[game_relations]\n{LEVELS}rating = novice, 300\ncommunities = a, 0, b c, 1, d, 2, a, 3, e, 4\n\
     [communities_relations]\n\
     a = 1 7, 2, 3,\n\
     d = 4, 5, 6, 7, 8, 9\n\
     f = 1\n\
     [monster_communities]\ncommunities = boar, 40,\n\
     [monster_relations]\nboar = 2,\n"
  ));
  let text: String = find(&import, "game/factions.ltx").expect("the factions");

  assert!(import.issues.is_empty(), "{:?}", import.issues);
  assert!(
    text.ends_with(
      "[faction.a]\nregards.a = 17\nregards.d = 3\n\n[faction.d]\nregards.a = 4\nregards.d = 6\nregards.e = 8\n\n[faction.e]\n"
    ),
    "{text}"
  );
  assert_eq!(
    list_notes(&import),
    [
      "[game_relations] communities: 'b c' is left out: 'b c' is no name: write lowercase letters, digits, '_' and '-'",
      "[game_relations] communities: 'a' is there twice, and only the first is imported",
      "[communities_relations] a: has 3 numbers for 5 names, and is imported as X-Ray reads it: by place, and 0 past \
       the last",
      "[communities_relations] d: has 6 numbers for 5 names, and is imported as X-Ray reads it: by place, and 0 past \
       the last",
      "[communities_relations] e: is missing, so it regards every other at 0",
      "[monster_relations] boar: regards 'boar' at 2, which X-Ray has no level for and the game takes as the nearest",
      "[communities_relations] a: '1 7' is no whole number, and is imported as 17, which X-Ray reads of it",
      "[game_relations]: nothing is imported of rating",
      "[communities_relations]: nothing is imported of f",
    ]
  );
}

#[test]
fn notes_the_other_relations_that_say_anything() {
  let import: XrayDefinitionImport = import(
    "[rank_relations]\nnovice = 0, 0\nmaster = 0, 0\n[reputation_relations]\ngood = 0, 50\n\
     [communities_sympathy]\nactor = 0.0\ndolg = 0.1\n[rank_kill_points]\nnovice = 1\n",
  );

  assert_eq!(
    list_notes(&import),
    [
      "[reputation_relations]: is not imported: no definition says how reputations regard each other yet",
      "[communities_sympathy]: is not imported: no definition says how much a faction feels what is done to one of its \
       own yet",
      "[rank_kill_points]: is not imported: no definition says how a kill changes a rank yet",
    ]
  );
}

#[test]
fn leaves_a_missing_level_to_be_written_by_hand() {
  let import: XrayDefinitionImport =
    import("[game_relations]\ncommunities = a, 0\nattitude_friend_threshold = 999\n[communities_relations]\na = 5\n");

  assert_eq!(
    list_notes(&import),
    ["[game_relations] attitude_neutal_threshold: is missing, so its level has no 'from' until one is written"]
  );
  assert_eq!(import.issues.count_failures(), 1, "{:?}", import.issues);
}

#[test]
fn refuses_definitions_that_give_another_number_than_the_table() {
  let config: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[monster_communities]\ncommunities = boar, 40\n[monster_relations]\nboar = 1\n",
  )
  .expect("the config");
  let relations: RelationImport = RelationImport::read(&ConfigReader::new(config.get_ltx()), &mut Vec::new());

  let load = |number: i32| -> RelationDefinitions {
    let text: String =
      format!("[relation_scale.species]\nlevels.friend.attitude = friendly\n[species.boar]\nregards.boar = {number}\n");

    RelationDefinitions::read(&mut DefinitionLoader::new(
      GameDefinitions::list_kinds(),
      &[DefinitionLayer {
        files: vec![DefinitionSource {
          path: String::from("species.ltx"),
          bytes: text.into_bytes(),
        }],
      }],
    ))
  };

  assert!(relations.check(&load(1)).is_ok());

  for loaded in [load(0), RelationDefinitions::default()] {
    assert_eq!(
      relations.check(&loaded).expect_err("another number").to_string(),
      "Invalid error: the written definitions do not give that the species 'boar' regards 'boar' at 1"
    );
  }
}

#[test]
fn gives_creatures_their_species_and_squads_their_faction() {
  let import: XrayDefinitionImport = import(&format!(
    "[game_relations]\n{LEVELS}communities = dolg, 0, monster, 1\n\
     [communities_relations]\ndolg = 0, 0\nmonster = 0, 0\n\
     [monster_communities]\ncommunities = human, 255, dog, 40\n\
     [monster_relations]\nhuman = 1, -1\ndog = -2, 1\n\
     [stalker]\nclass = AI_STL_S\nspecies = human\n\
     [dog_weak]\nclass = SM_DOG_S\nspecies = Dog\n\
     [cat]\nclass = SM_CAT_S\nspecies = cat\n\
     [squad_base]\nclass = ON_OFF_S\n\
     [dolg_squad]\nclass = ON_OFF_S\nfaction = dolg\n\
     [dog_squad]\nclass = ON_OFF_S\nfaction = monster_predatory_day\n\
     [lost_squad]\nclass = ON_OFF_S\nfaction = lost\n"
  ));
  let creatures: String = find(&import, "creatures/creatures.ltx").expect("the creatures");
  let squads: String = import
    .files
    .iter()
    .filter(|file| file.path.starts_with("entities/"))
    .map(|file| file.text.replace("\r\n", "\n"))
    .collect();
  let species = |name: &str| find_field(&creatures, &format!("[creature.{name}]"), "species");
  let faction = |name: &str| find_field(&squads, &format!("[entity.{name}]"), "faction");

  assert_eq!(species("stalker"), Some("human"));
  assert_eq!(species("dog_weak"), Some("dog"));
  assert_eq!(species("cat"), None);
  assert_eq!(faction("dolg_squad"), Some("dolg"));
  assert_eq!(
    faction("dog_squad"),
    Some("monster"),
    "as the scripts compare squads of monsters"
  );
  assert_eq!(faction("squad_base"), None);
  assert_eq!(faction("stalker"), None, "a stalker has its character's");

  let notes: Vec<String> = list_notes(&import);

  for note in [
    "[cat] species: is left out: no definition is imported for 'cat'",
    "[lost_squad] faction: is left out: no definition is imported for 'lost'",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }
}

/// Returns the value of `field` under `header` in `text`.
fn find_field<'a>(text: &'a str, header: &str, field: &str) -> Option<&'a str> {
  text
    .split_once(header)?
    .1
    .lines()
    .skip(1)
    .take_while(|line| !line.starts_with('['))
    .find_map(|line| line.strip_prefix(field)?.strip_prefix(" = "))
}

#[test]
fn finds_a_spawned_faction_by_its_place_in_the_list() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    &format!(
      "[game_relations]\n{LEVELS}communities = actor, 5, b c, 1, dolg, 9, b_c, 2\n\
       [communities_relations]\nactor = 0, 0, 0, 0\ndolg = 0, 0, 0, 0\nb_c = 0, 0, 0, 0\n\
       [squad]\nfaction = b c\n"
    ),
  )
  .expect("the config");
  let relations: RelationImport = RelationImport::read(&ConfigReader::new(system.get_ltx()), &mut Vec::new());

  assert_eq!(relations.read_spawned_faction(0), Ok(Some("actor")));
  assert_eq!(
    relations.read_spawned_faction(2),
    Ok(Some("dolg")),
    "the one left out keeps its place"
  );
  assert_eq!(relations.read_spawned_faction(u32::MAX), Ok(None), "none of its own");

  assert!(
    relations
      .read_squad_faction(system.get_ltx().section("squad").expect("the squad"))
      .is_err(),
    "no other faction stands for the one left out"
  );

  for place in [1, 4] {
    assert_eq!(
      relations.read_spawned_faction(place),
      Err(format!(
        "is left out: no definition is imported for 'community {place}'"
      ))
    );
  }
}
