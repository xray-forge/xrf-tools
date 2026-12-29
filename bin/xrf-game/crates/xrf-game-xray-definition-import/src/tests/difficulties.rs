//! The player's hits at each of X-Ray's difficulties.

use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const ACTOR: &str = "\
[actor]
class = S_ACTOR
immunities_sect = actor_immunities_gd_novice
health_hit_part = 1
power_hit_part = 1
bleeding_v = 0
wound_incarnation_v = 0
min_wound_size = 0
radiation_v = 0
radiation_health_v = 0
satiety_health_v = 0
satiety_critical = 0
";

/// Writes the immunities and the last chance of `level`, the first by one factor and without the one for explosions.
fn write_level(level: &str, factor: f32, last_chance: &str) -> String {
  let factors: String = [
    "burn",
    "shock",
    "chemical_burn",
    "radiation",
    "telepatic",
    "wound",
    "fire_wound",
    "strike",
  ]
  .map(|hit| format!("{hit}_immunity = {factor}\n"))
  .concat();

  format!("[actor_immunities_gd_{level}]\n{factors}[actor_thd_gd_{level}]\n{last_chance}")
}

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

#[test]
fn gives_each_preset_the_players_immunities_and_last_chance_in_place_of_the_actors() {
  let spared: &str = "killing_hit_treshold = 0.2\nlast_chance_health = 0.1\ninvulnerable_time = 500\n";
  let import: XrayDefinitionImport = import(&format!(
    "{ACTOR}{}{}{}{}",
    write_level("novice", 0.25, spared),
    write_level("stalker", 0.5, spared),
    write_level("veteran", 0.75, "killing_hit_treshold = 0\n"),
    write_level("master", 1.0, ""),
  ));
  let text: String = find(&import, "game/difficulties.ltx").expect("the difficulty");

  assert_eq!(import.issues.count_failures(), 0, "{:?}", import.issues);
  assert!(
    text.starts_with(
      "[difficulty.gameplay]\ndefault = stalker\n\n[difficulty.gameplay.presets.novice]\n\
       killing_hit_threshold = 0.2\nlast_chance_health = 0.1\ninvulnerable_time = 0.5\nimmunities.burn = 0.25\n"
    ),
    "{text}"
  );
  assert!(
    text.contains(
      "[difficulty.gameplay.presets.master]\nkilling_hit_threshold = 0\nlast_chance_health = 0\ninvulnerable_time = 0\n"
    ),
    "a level without a last chance takes away the actor's own: {text}"
  );
  assert!(
    !find(&import, "creatures/creatures.ltx")
      .expect("the actor")
      .contains("immunities"),
    "the actor names none"
  );
  assert_eq!(find(&import, "creatures/immunities.ltx"), None, "nobody names them");
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    ["novice", "stalker", "veteran", "master"]
      .map(|level| format!("[actor_immunities_gd_{level}] explosion_immunity: is missing, so it is written as 1"))
  );
}

#[test]
fn keeps_the_actors_own_immunities_when_a_level_has_none_and_gives_the_last_chances_there_are() {
  let import: XrayDefinitionImport = import(&format!(
    "{ACTOR}{}",
    write_level("novice", 0.25, "killing_hit_treshold = 0.2\nlast_chance_health = 0.1\n")
  ));
  let text: String = find(&import, "game/difficulties.ltx").expect("the difficulty");

  assert!(
    text.contains("[difficulty.gameplay.presets.novice]\nkilling_hit_threshold = 0.2\nlast_chance_health = 0.1\n"),
    "{text}"
  );
  assert!(
    text.contains("[difficulty.gameplay.presets.master]\nkilling_hit_threshold = 0\nlast_chance_health = 0\n"),
    "a level without a section spares nobody: {text}"
  );
  assert!(!text.contains("immunities"), "{text}");
  assert!(
    find(&import, "creatures/creatures.ltx")
      .expect("the actor")
      .contains("immunities = actor_immunities_gd_novice")
  );
  assert!(find(&import, "creatures/immunities.ltx").is_some());

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for level in ["stalker", "veteran", "master"] {
    let note: String =
      format!("[actor_immunities_gd_{level}]: is missing, so no difficulty gives the player's immunities");

    assert!(notes.contains(&note), "{notes:?}");
  }
}

#[test]
fn gives_no_difficulty_without_anything_that_differs_by_level() {
  let import: XrayDefinitionImport = import(&ACTOR.replace("actor_immunities_gd_novice", "own"));

  assert_eq!(find(&import, "game/difficulties.ltx"), None);
}
