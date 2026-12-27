//! Reading of values, parts and lists, and the issues of those that do not read.

use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::tests::fixtures::{BASE, Effect, EffectChange, FireMode, Loaded, RIFLE, Weapon, layer, load, load_mod};

#[test]
fn a_definition_reads_into_its_type_with_its_parts_lists_and_defaults() {
  let loaded: Loaded = load(RIFLE);
  let rifle: &Weapon = &loaded.weapons["wpn_ak74"];
  let bleeding: &Effect = &loaded.effects["bleeding"];

  assert!(loaded.issues.is_empty(), "{:?}", loaded.lines());
  assert_eq!(rifle.fire.rate, 570.0);
  assert_eq!(rifle.fire.modes, [FireMode::Single, FireMode::Automatic]);
  assert_eq!(rifle.on_hit.as_ref().map(|effect| effect.get_name()), Some("bleeding"));
  assert_eq!(rifle.sway, None);
  assert_eq!(
    bleeding.changes,
    [
      EffectChange {
        attribute: String::from("health"),
        amount: -0.1,
      },
      EffectChange {
        attribute: String::from("power"),
        amount: -0.2,
      },
    ]
  );
  assert!(loaded.effects["burning"].changes.is_empty());
  assert_eq!(load("[weapon.a.fire]\nrate = 1\n").weapons["a"].hud_scale, 1.0);
}

#[test]
fn everything_wrong_with_a_definition_is_told_at_once() {
  let loaded: Loaded = load(
    "\
[weapon.wpn_ak74]
hud_scale = 0
on_hit = bleding

[weapon.wpn_ak74.fire]
rate = 9000
modes = single, automtic

[effect.bleeding]
kind = forever
changes.1.amount = 10 m
",
  );

  assert_eq!(
    loaded.lines(),
    [
      "base.ltx:2: failure: [weapon.wpn_ak74] hud_scale: is 0, and takes a number above 0 to 2",
      "base.ltx:3: failure: [weapon.wpn_ak74] on_hit: nothing declares [effect.bleding]; did you mean 'bleeding'?",
      "base.ltx:6: failure: [weapon.wpn_ak74] fire.rate: is 9000, and takes a number above 0 to 6000 rounds a minute",
      "base.ltx:7: failure: [weapon.wpn_ak74] fire.modes: 'automtic' is no choice; did you mean 'automatic'?",
      "base.ltx:10: failure: [effect.bleeding] kind: 'forever' is none of instant, timed",
      "base.ltx:11: failure: [effect.bleeding] changes.1.attribute: is missing",
      "base.ltx:11: failure: [effect.bleeding] changes.1.amount: '10 m' is no number",
    ]
  );
  assert!(loaded.weapons.is_empty() && loaded.effects.is_empty());
}

#[test]
fn a_missing_field_is_told_at_its_part_or_at_the_header() {
  assert_eq!(
    load("[weapon.a]\n\n[weapon.b]\nfire.modes = single\n").lines(),
    [
      "base.ltx:1: failure: [weapon.a] fire.rate: is missing",
      "base.ltx:4: failure: [weapon.b] fire.rate: is missing",
    ]
  );
}

#[test]
fn a_part_that_may_be_left_out_is_read_whole_once_any_of_it_is_written() {
  let sway = |text: &str| load(&format!("[weapon.a]\nfire.rate = 1\n{text}\n"));

  assert_eq!(
    sway("sway.amplitude = 0.1").weapons["a"]
      .sway
      .as_ref()
      .map(|it| it.amplitude),
    Some(0.1)
  );
  assert_eq!(
    sway("sway.amplitud = 0.1").lines(),
    [
      "base.ltx:3: warning: [weapon.a] sway.amplitud: nothing reads it; did you mean 'amplitude'?",
      "base.ltx:3: failure: [weapon.a] sway.amplitude: is missing",
    ]
  );
}

#[test]
fn a_part_s_header_with_nothing_of_it_written_is_a_warning() {
  assert_eq!(
    load("[weapon.a]\nfire.rate = 1\n[weapon.a.sway]\n[weapon.a.fire]\n[effect.b]\nkind = timed\n").lines(),
    ["base.ltx:3: warning: [weapon.a] sway: holds nothing, so it reads as left out"]
  );
  assert_eq!(
    load_mod("![weapon.wpn_ak74.sway]\n").lines(),
    ["mod.ltx:1: warning: [weapon.wpn_ak74] sway: holds nothing, so it reads as left out"]
  );
}

#[test]
fn what_nothing_reads_is_a_warning_and_the_definition_still_loads() {
  let loaded: Loaded = load(
    "\
[weapon.a]
fire.rate = 1
colour.red = 1
colour.green = 1

[wepon.b]
fire.rate = 1
",
  );

  assert_eq!(
    loaded.lines(),
    [
      "base.ltx:3: warning: [weapon.a] colour: nothing reads it",
      "base.ltx:6: warning: [wepon.b]: nothing reads definitions of kind 'wepon'; did you mean 'weapon'?",
    ]
  );
  assert_eq!(loaded.issues.count_failures(), 0);
  assert!(loaded.weapons.contains_key("a"));
}

#[test]
fn a_field_written_in_another_shape_is_a_failure() {
  let tell = |text: &str| {
    load(&format!(
      "[weapon.a]\nfire.rate = 1\n[effect.b]\nkind = timed\n{text}\n"
    ))
    .lines()
  };

  assert_eq!(
    tell("kind.length = 1"),
    ["base.ltx:5: failure: [effect.b] kind: holds one value, not fields of its own"]
  );
  assert_eq!(
    tell("changes = health"),
    ["base.ltx:5: failure: [effect.b] changes: is a list of records, each numbered: write its fields under 1, 2, 3"]
  );
}

#[test]
fn a_numbered_list_counts_from_one_with_no_gap() {
  let tell = |numbers: &[&str]| {
    let lines: String = numbers
      .iter()
      .map(|number| format!("{number}.attribute = power\n{number}.amount = 1\n"))
      .collect();

    load(&format!("[effect.a]\nkind = timed\n[effect.a.changes]\n{lines}")).lines()
  };

  assert!(tell(&["2", "1", "3", "10", "4", "5", "6", "7", "8", "9"]).is_empty());
  assert_eq!(
    tell(&["1", "3"]),
    ["base.ltx:6: failure: [effect.a] changes.3: the list has no 2: number its records from 1 with no gap"]
  );
  assert_eq!(
    tell(&["1", "02"]),
    ["base.ltx:6: failure: [effect.a] changes.02: '02' is no number of a list: write 1, 2, 3"]
  );
}

#[test]
fn a_record_named_by_a_word_is_a_failure_rather_than_lost() {
  for before in ["", "changes.1.attribute = power\nchanges.1.amount = 1\n"] {
    let lines: Vec<String> = load(&format!("[effect.a]\nkind = timed\n{before}changes.first.amount = 1\n")).lines();

    assert!(
      lines.len() == 1 && lines[0].contains("changes.first: is a record of a list, which is named by its number"),
      "{lines:?}"
    );
  }
}

#[test]
fn a_text_reads_in_one_way_alone() {
  use crate::read::definition_value::DefinitionValue;

  assert!(f32::parse("inf").is_err() && f32::parse("NaN").is_err() && f32::parse("1e99").is_err());
  assert!(u32::parse("2.5").is_err() && u32::parse("-1").is_err());
  assert_eq!(
    u8::parse("256"),
    Err(String::from("'256' is no whole number from 0 to 255"))
  );
  assert!(bool::parse("on").is_err() && bool::parse("true") == Ok(true));
  assert_eq!(String::parse("\"a; b\""), Ok(String::from("a; b")));
  assert!(String::parse("").is_err() && String::parse("\"\"").is_err());
  assert!(String::parse("\"a").is_err() && String::parse("b\"").is_err() && String::parse("\"").is_err());
}

#[test]
fn a_system_s_own_failure_stands_at_the_field_it_blames() {
  let mut loader: DefinitionLoader =
    DefinitionLoader::new(DefinitionKinds::default().with::<Weapon>(), &[layer(&[(BASE, RIFLE)])]);

  loader.push_failure::<Weapon>("wpn_ak74", "fire.modes", "two modes are one too many");
  loader.push_failure::<Weapon>("wpn_ak74", "fire", "shoots");
  loader.push_failure::<Weapon>("wpn_ak74", "sway", "is missing");
  loader.push_failure::<Weapon>("wpn_ak47", "fire", "is a definition nothing declares");

  let told: Vec<String> = loader.finish().iter().map(ToString::to_string).collect();

  assert_eq!(
    told
      .iter()
      .filter(|line| line.contains("failure"))
      .collect::<Vec<&String>>(),
    [
      "base.ltx:1: failure: [weapon.wpn_ak74] sway: is missing",
      "base.ltx:6: failure: [weapon.wpn_ak74] fire: shoots",
      "base.ltx:7: failure: [weapon.wpn_ak74] fire.modes: two modes are one too many",
    ]
  );
}

#[test]
fn a_number_is_held_to_its_bounds_as_the_game_stores_it() {
  let tell = |scale: &str| load(&format!("[weapon.a]\nhud_scale = {scale}\nfire.rate = 1\n")).lines();

  assert_eq!(
    tell("1e-60"),
    ["base.ltx:2: failure: [weapon.a] hud_scale: is 1e-60, which is stored as 0, and takes a number above 0 to 2"]
  );
  assert_eq!(tell("1e-30"), [""; 0]);
  assert_eq!(
    load("[weapon.a]\nfire.rate = 1\nsway.amplitude = 0.1\n").lines(),
    [""; 0],
    "0.1 is within a bound of 0.1, though its `f32` is above"
  );
}
