use xrf_collections::BTreeMap;

use crate::rule::{SoundDirectory, SoundMask, SoundRule, SoundRuleScope};
use crate::settings::{SoundRuleTie, SoundSettings, SoundSettingsOverride, SoundSettingsTable};

const SHOT: &str = "weapons\\ak74\\shot_1";

fn volume(volume: f32) -> SoundSettingsOverride {
  SoundSettingsOverride {
    volume: Some(volume),
    ..SoundSettingsOverride::default()
  }
}

fn preset(name: &str) -> SoundSettingsOverride {
  SoundSettingsOverride {
    preset: Some(String::from(name)),
    ..SoundSettingsOverride::default()
  }
}

fn directory(path: &str, settings: SoundSettingsOverride) -> SoundRule {
  SoundRule {
    name: String::from(path),
    scope: SoundRuleScope::Directory(SoundDirectory::new(path).unwrap()),
    settings,
  }
}

fn files(name: &str, masks: &[&str], settings: SoundSettingsOverride) -> SoundRule {
  SoundRule {
    name: String::from(name),
    scope: SoundRuleScope::Files(masks.iter().map(|mask| SoundMask::new(mask).unwrap()).collect()),
    settings,
  }
}

fn create_table(rules: Vec<SoundRule>) -> SoundSettingsTable {
  let gunshot: SoundSettings = SoundSettings {
    min_distance: 5.0,
    noise_distance: 55.0,
    ..SoundSettings::default()
  };

  SoundSettingsTable::new(BTreeMap::from([(String::from("gunshot"), gunshot)]), rules).unwrap()
}

#[test]
fn the_closest_fit_wins() {
  let mut rules: Vec<SoundRule> = vec![
    files("exact", &[SHOT], volume(0.5)),
    // Named so that the order of the names is not the order of the fits.
    files("mask_b", &["weapons\\ak74\\shot_*"], volume(0.4)),
    files("mask_a", &["weapons\\*\\shot_*"], volume(0.3)),
    directory("weapons\\ak74", volume(0.2)),
    directory("weapons", volume(0.1)),
  ];
  let get_volume = |rules: &[SoundRule]| create_table(rules.to_vec()).resolve(SHOT).unwrap().volume;

  for expected in [0.5, 0.4, 0.3, 0.2, 0.1] {
    assert_eq!(get_volume(&rules), expected);
    assert_eq!(
      create_table(rules.clone()).list_rules(SHOT).unwrap()[0].name,
      rules[0].name
    );

    rules.remove(0);
  }

  assert_eq!(get_volume(&rules), SoundSettings::default().volume);
}

#[test]
fn a_setting_left_out_comes_from_the_next_that_fits() {
  let table: SoundSettingsTable = create_table(vec![
    files(
      "exact",
      &[SHOT],
      SoundSettingsOverride {
        noise_distance: Some(70.0),
        ..volume(0.5)
      },
    ),
    directory(
      "weapons\\ak74",
      SoundSettingsOverride {
        max_distance: Some(200.0),
        ..volume(0.2)
      },
    ),
    directory(
      "weapons",
      SoundSettingsOverride {
        max_distance: Some(100.0),
        min_distance: Some(2.0),
        is_occluded: Some(false),
        ..SoundSettingsOverride::default()
      },
    ),
  ]);

  assert_eq!(
    table.resolve(SHOT).unwrap(),
    SoundSettings {
      min_distance: 2.0,
      max_distance: 200.0,
      volume: 0.5,
      noise_distance: 70.0,
      is_occluded: false,
    }
  );
}

#[test]
fn a_preset_sets_everything_the_closer_ones_leave_out() {
  let table: SoundSettingsTable = create_table(vec![
    files("exact", &[SHOT], volume(0.5)),
    files(
      "mask",
      &["weapons\\ak74\\shot_*"],
      SoundSettingsOverride {
        noise_distance: Some(40.0),
        ..preset("gunshot")
      },
    ),
    directory(
      "weapons",
      SoundSettingsOverride {
        max_distance: Some(100.0),
        ..SoundSettingsOverride::default()
      },
    ),
  ]);

  assert_eq!(
    table.resolve(SHOT).unwrap(),
    SoundSettings {
      min_distance: 5.0,
      max_distance: 300.0,
      volume: 0.5,
      noise_distance: 40.0,
      is_occluded: true,
    }
  );
}

#[test]
fn the_first_rule_by_name_wins_a_tie() {
  let table: SoundSettingsTable = create_table(vec![
    files("b", &["weapons\\ak74\\*hot_1"], volume(0.2)),
    files("a", &["weapons\\ak74\\shot_*"], volume(0.1)),
  ]);

  assert_eq!(table.resolve(SHOT).unwrap().volume, 0.1);
}

#[test]
fn a_tie_is_told_where_the_names_decide_a_setting() {
  let list_ties = |rules: Vec<SoundRule>| -> Vec<String> {
    let table: SoundSettingsTable = create_table(rules);
    let ties: Vec<SoundRuleTie<'_>> = table.list_ties(SHOT).unwrap();

    ties.iter().map(|it| format!("{} {}", it.winner, it.loser)).collect()
  };
  let quiet = || volume(0.5);
  let loud = || volume(2.0);
  let near = || SoundSettingsOverride {
    max_distance: Some(20.0),
    ..SoundSettingsOverride::default()
  };
  let mask = "weapons\\ak74\\shot_*";
  let equal_mask = "weapons\\ak74\\*hot_1";

  for (rules, expected) in [
    (
      vec![files("b", &[SHOT], loud()), files("a", &[SHOT], quiet())],
      vec!["a b"],
    ),
    (
      vec![files("a", &[mask], quiet()), files("b", &[equal_mask], loud())],
      vec!["a b"],
    ),
    // A preset sets every setting.
    (
      vec![files("a", &[SHOT], near()), files("b", &[SHOT], preset("gunshot"))],
      vec!["a b"],
    ),
    // Neither changes what the other sets.
    (vec![files("a", &[SHOT], near()), files("b", &[SHOT], loud())], vec![]),
    (vec![files("a", &[SHOT], loud()), files("b", &[SHOT], loud())], vec![]),
    // One is closer.
    (vec![files("a", &[mask], quiet()), files("b", &[SHOT], loud())], vec![]),
    (
      vec![directory("weapons", quiet()), directory("weapons\\ak74", loud())],
      vec![],
    ),
    // A closer rule sets it.
    (
      vec![
        files("a", &[mask], quiet()),
        files("b", &[mask], loud()),
        files("c", &[SHOT], quiet()),
      ],
      vec![],
    ),
    // The second does not count beside the third, as the first sets the volume.
    (
      vec![
        files("a", &[SHOT], quiet()),
        files("b", &[SHOT], near()),
        files("c", &[SHOT], loud()),
      ],
      vec!["a c"],
    ),
    // One rule by two of its names.
    (vec![files("a", &[mask, equal_mask], loud())], vec![]),
  ] {
    let names: Vec<String> = rules.iter().map(|it| format!("{:?}", it.scope)).collect();

    assert_eq!(list_ties(rules), expected, "{names:?}");
  }
}

#[test]
fn a_directory_is_not_one_whose_name_goes_on() {
  let table: SoundSettingsTable = create_table(vec![directory("weapons\\ak", volume(0.5))]);

  assert_eq!(table.resolve(SHOT).unwrap(), SoundSettings::default());
  assert_eq!(table.resolve("weapons\\ak\\shot_1").unwrap().volume, 0.5);
}

#[test]
fn a_rule_and_a_sound_take_either_slash_and_any_case() {
  let table: SoundSettingsTable = create_table(vec![directory("Weapons/AK74", volume(0.5))]);

  assert_eq!(table.resolve(SHOT).unwrap().volume, 0.5);
  assert_eq!(table.resolve("weapons/ak74/SHOT_1").unwrap().volume, 0.5);
  assert!(table.resolve("weapons\\\\shot_1").is_err());
}

#[test]
fn an_unknown_preset_is_refused() {
  let rule: SoundRule = directory("weapons", preset("cannon"));

  assert_eq!(
    SoundSettingsTable::new(BTreeMap::new(), vec![rule])
      .unwrap_err()
      .to_string(),
    "Invalid error: the sound rule 'weapons' names the preset 'cannon', which does not exist"
  );
}
