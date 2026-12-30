use xrf_collections::BTreeMap;

use crate::rule::{SoundDirectory, SoundMask, SoundRule, SoundRuleScope};
use crate::settings::{SoundSettings, SoundSettingsOverride, SoundSettingsTable};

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
  let get_volume = |rules: &[SoundRule], beside: Option<&SoundSettingsOverride>| {
    create_table(rules.to_vec()).resolve(SHOT, beside).unwrap().volume
  };

  assert_eq!(get_volume(&rules, Some(&volume(0.6))), 0.6);

  for expected in [0.5, 0.4, 0.3, 0.2, 0.1] {
    assert_eq!(get_volume(&rules, None), expected);
    assert_eq!(
      create_table(rules.clone()).list_rules(SHOT).unwrap()[0].name,
      rules[0].name
    );

    rules.remove(0);
  }

  assert_eq!(get_volume(&rules, None), SoundSettings::default().volume);
}

#[test]
fn a_setting_left_out_comes_from_the_next_that_fits() {
  let table: SoundSettingsTable = create_table(vec![
    files("exact", &[SHOT], volume(0.5)),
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
  let beside: SoundSettingsOverride = SoundSettingsOverride {
    noise_distance: Some(70.0),
    ..SoundSettingsOverride::default()
  };

  assert_eq!(
    table.resolve(SHOT, Some(&beside)).unwrap(),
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
    table.resolve(SHOT, None).unwrap(),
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

  assert_eq!(table.resolve(SHOT, None).unwrap().volume, 0.1);
}

#[test]
fn a_directory_is_not_one_whose_name_goes_on() {
  let table: SoundSettingsTable = create_table(vec![directory("weapons\\ak", volume(0.5))]);

  assert_eq!(table.resolve(SHOT, None).unwrap(), SoundSettings::default());
  assert_eq!(table.resolve("weapons\\ak\\shot_1", None).unwrap().volume, 0.5);
}

#[test]
fn a_rule_and_a_sound_take_either_slash_and_any_case() {
  let table: SoundSettingsTable = create_table(vec![directory("Weapons/AK74", volume(0.5))]);

  assert_eq!(table.resolve(SHOT, None).unwrap().volume, 0.5);
  assert_eq!(table.resolve("weapons/ak74/SHOT_1", None).unwrap().volume, 0.5);
  assert!(table.resolve("weapons\\\\shot_1", None).is_err());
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
  assert_eq!(
    create_table(Vec::new())
      .resolve(SHOT, Some(&preset("cannon")))
      .unwrap_err()
      .to_string(),
    "Invalid error: the sound preset 'cannon' does not exist"
  );
}
