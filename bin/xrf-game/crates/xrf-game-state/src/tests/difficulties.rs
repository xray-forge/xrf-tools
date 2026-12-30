//! Difficulties of a tree's definitions: what a load refuses, and how presets and values set by hand join.

use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;
use xrf_game_health::{DamageTypeValues, HealthOverrides};
use xrf_game_objects::ObjectId;

use crate::difficulty::difficulty_choice::DifficultyChoice;
use crate::difficulty::difficulty_command::DifficultyCommand;
use crate::difficulty::difficulty_values::DifficultyValues;
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, create_loader, read_definitions};
use crate::fixtures::difficulty_fixtures::{DIFFICULTIES, choose_presets};
use crate::spawn::game_definitions::GameDefinitions;

type Choices = BTreeMap<String, DifficultyChoice>;

fn list_issues(definitions: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = create_loader(definitions);

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

fn preset(difficulty: &str, preset: &str) -> DifficultyCommand {
  DifficultyCommand::SetPreset {
    difficulty: String::from(difficulty),
    preset: String::from(preset),
  }
}

fn value(difficulty: &str, path: &str, value: &str) -> DifficultyCommand {
  DifficultyCommand::SetValue {
    difficulty: String::from(difficulty),
    path: String::from(path),
    value: String::from(value),
  }
}

/// Applies `commands` to the default presets, and returns the choices with their values or the first refusal.
fn play(commands: &[DifficultyCommand]) -> Result<(Choices, DifficultyValues), String> {
  let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{DIFFICULTIES}"));
  let mut choices: Choices = Choices::new();

  definitions.difficulties.complete(&mut choices);

  let mut values: DifficultyValues = definitions
    .difficulties
    .join(&choices, definitions.get_names())
    .expect("the default presets");

  for command in commands {
    choices = definitions
      .difficulties
      .change(&choices, command.clone())
      .map_err(|error| error.to_string())?;
    values = definitions
      .difficulties
      .join(&choices, definitions.get_names())
      .map_err(|error| error.to_string())?;
  }

  Ok((choices, values))
}

#[test]
fn has_the_values_of_a_game_without_difficulties_where_none_is_written() {
  let definitions: GameDefinitions = GameDefinitions::default();

  assert_eq!(
    definitions
      .difficulties
      .join(&Choices::new(), definitions.get_names())
      .expect("no values"),
    DifficultyValues::default()
  );
}

#[test]
fn joins_the_presets_of_every_difficulty_and_keeps_the_order_they_are_written_in() {
  let definitions: GameDefinitions = read_definitions(DIFFICULTIES);
  let survival = definitions.difficulties.get("my_mod.survival").expect("declared");

  assert_eq!(
    survival.presets.keys().collect::<Vec<_>>(),
    ["story", "easy", "normal", "hard", "brutal"]
  );

  let (choices, values) = play(&[preset("my_mod.survival", "hard"), preset("gameplay", "master")]).expect("played");

  assert_eq!(
    choices,
    choose_presets(&[("gameplay", "master"), ("my_mod.survival", "hard")]).difficulties
  );
  assert_eq!(values.damage_dealt, 0.8);
  assert_eq!(values.death_loot.expect("counts").get_name(), "master");
}

#[test]
fn drops_the_values_set_by_hand_of_the_difficulty_whose_preset_is_chosen_alone() {
  let by_hand = [
    value("my_mod.survival", "damage_dealt", "0.65"),
    value("gameplay", "death_loot", "master"),
  ];
  let (choices, values) = play(&by_hand).expect("played");

  assert_eq!(values.damage_dealt, 0.65);
  assert_eq!(values.death_loot.expect("counts").get_name(), "master");
  assert_eq!(
    choices["my_mod.survival"].to_string(),
    "normal (damage_dealt = 0.65 by hand)"
  );

  let [damage, loot] = by_hand;
  let (choices, values) = play(&[damage, loot, preset("my_mod.survival", "normal")]).expect("played");

  assert_eq!(values.damage_dealt, 1.0);
  assert!(choices["my_mod.survival"].values.is_empty());
  assert_eq!(choices["gameplay"].values.len(), 1);
}

#[test]
fn sets_how_the_player_takes_hits_and_keeps_its_own_values_for_what_is_left_out() {
  let player: ObjectId = ObjectId::of_index(3);
  let unchanged: DifficultyValues = play(&[]).expect("played").1;
  let changed: DifficultyValues = play(&[
    value("gameplay", "damage_taken", "0.5"),
    value("gameplay", "immunities.burn", "0.3"),
    value("gameplay", "killing_hit_threshold", "0.2"),
    value("gameplay", "last_chance_health", "0.1"),
    value("gameplay", "invulnerable_time", "0.5"),
  ])
  .expect("played")
  .1;

  assert_eq!(unchanged.get_health_overrides(player), HealthOverrides::new(player));
  assert_eq!(
    changed.get_health_overrides(player),
    HealthOverrides {
      creature: player,
      damage_taken: 0.5,
      immunities: &DamageTypeValues::from(BTreeMap::from([(String::from("burn"), 0.3)])),
      killing_hit_threshold: Some(0.2),
      last_chance_health: Some(0.1),
      invulnerable_time: Some(0.5),
    }
  );
}

#[test]
fn refuses_what_no_definition_declares_and_a_value_that_does_not_read_or_belongs_to_another() {
  for (command, refusal) in [
    (
      preset("gamplay", "master"),
      "no definition declares a difficulty 'gamplay'; did you mean 'gameplay'?",
    ),
    (
      value("economy", "damage_dealt", "1"),
      "no definition declares a difficulty 'economy'",
    ),
    (
      preset("gameplay", "mastr"),
      "difficulty 'gameplay' has no preset 'mastr'; did you mean 'master'?",
    ),
    (
      value("my_mod.survival", "damage_dealt", "-1"),
      "difficulty value 'damage_dealt': is -1, and takes a number from 0",
    ),
    (
      value("my_mod.survival", "damage_delt", "1"),
      "difficulty value 'damage_delt': nothing reads it; did you mean 'damage_dealt'?",
    ),
    (
      value("gameplay", "immunities.brun", "1"),
      "difficulty value 'immunities.brun': nothing declares [damage_type.brun]; did you mean 'burn'?",
    ),
    (
      value("gameplay", "immunities.burn", "-1"),
      "difficulty value 'immunities.burn': is -1, and takes a number from 0",
    ),
    (
      value("gameplay", "death_loot", "mastr"),
      "difficulty value 'death_loot': nothing declares [loot_counts.mastr]; did you mean 'master'?",
    ),
    (
      value("gameplay", "damage_dealt", "2"),
      "difficulty 'gameplay' cannot set 'damage_dealt', which is a value of 'my_mod.survival'",
    ),
  ] {
    assert_eq!(play(&[command]).expect_err("refused"), refusal);
  }
}

#[test]
fn refuses_a_value_that_another_difficulty_has_set_by_hand_though_no_preset_sets_it() {
  // Nothing reads `prices`, which a load warns of, so neither preset sets a value.
  let mut loader: DefinitionLoader = create_loader(
    "[difficulty.a]\ndefault = one\npresets.one.prices = 1\n[difficulty.b]\ndefault = one\npresets.one.prices = 1\n",
  );
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);
  let choices: Choices = definitions
    .difficulties
    .change(
      &choose_presets(&[("a", "one"), ("b", "one")]).difficulties,
      value("a", "damage_dealt", "2"),
    )
    .expect("a value of no difficulty yet");

  assert_eq!(
    definitions
      .difficulties
      .change(&choices, value("b", "damage_dealt", "3"))
      .expect_err("refused")
      .to_string(),
    "difficulty 'b' cannot set 'damage_dealt', which is a value of 'a'"
  );
}

#[test]
fn fails_the_load_for_a_default_that_is_no_preset_a_value_of_two_difficulties_and_a_bad_value() {
  assert_eq!(
    list_issues("[difficulty.a]\ndefault = hrd\npresets.hard.damage_dealt = 1\n"),
    [
      "definitions.ltx:2: failure: [difficulty.a] default: is 'hrd', which is no preset of the difficulty; did you \
       mean 'hard'?"
    ]
  );
  assert_eq!(
    list_issues(
      "[difficulty.a]\ndefault = hard\npresets.hard.damage_dealt = 1\n[difficulty.b]\ndefault = \
       hard\npresets.hard.damage_dealt = 2\n"
    ),
    [
      "definitions.ltx:6: failure: [difficulty.b] presets.hard.damage_dealt: is a value of [difficulty.a], and only \
       one difficulty may set it"
    ]
  );
  assert_eq!(
    list_issues("[difficulty.a]\ndefault = hard\npresets.hard = { damage_dealt = -1, death_loot = none }\n"),
    [
      "definitions.ltx:3: failure: [difficulty.a] presets.hard.damage_dealt: is -1, and takes a number from 0",
      "definitions.ltx:3: failure: [difficulty.a] presets.hard.death_loot: nothing declares [loot_counts.none]",
    ]
  );
}

#[test]
fn plays_a_preset_with_a_field_that_a_load_warns_of() {
  let text: &str = "[difficulty.a]\ndefault = hard\npresets.hard = { damage_dealt = 0.5, prices = 2 }\n";
  let mut loader: DefinitionLoader = create_loader(text);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);

  assert_eq!(loader.finish().count_failures(), 0);
  assert_eq!(
    definitions
      .difficulties
      .join(&choose_presets(&[("a", "hard")]).difficulties, definitions.get_names())
      .expect("the known value")
      .damage_dealt,
    0.5
  );
}

#[test]
fn reads_a_difficulty_and_its_preset_in_one_word() {
  assert_eq!(
    DifficultyChoice::parse("my_mod.survival:hard"),
    Ok((String::from("my_mod.survival"), DifficultyChoice::new("hard")))
  );

  for word in ["hard", ":hard", "gameplay:"] {
    assert_eq!(
      DifficultyChoice::parse(word),
      Err(format!(
        "'{word}' does not name a difficulty and its preset: write <difficulty>:<preset>"
      ))
    );
  }
}
