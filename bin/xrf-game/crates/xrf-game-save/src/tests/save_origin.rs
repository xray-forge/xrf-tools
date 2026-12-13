use crate::tests::sample;
use crate::{SaveDifference, SaveKeySpace, SaveOrigin};

#[test]
fn finds_no_difference_from_the_same_origin_and_proves_it() {
  let origin: SaveOrigin = sample::origin();

  assert!(origin.compare(&origin).is_empty());
  assert!(origin.is_provable_by(&origin));
}

/// Each difference is listed, in the order a warning shows them, and none is provable.
#[test]
fn lists_every_difference_in_order() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.build.commit = Some("1111111aaaa".to_owned());
  current.spawn = "zaton".to_owned();
  current.level.identity = 7;
  current.key_spaces[0].keys = vec!["bleeding".to_owned(), "burning".to_owned(), "shock".to_owned()];

  let differences: Vec<SaveDifference> = saved.compare(&current);
  let lines: Vec<String> = differences.iter().map(ToString::to_string).collect();

  assert_eq!(
    lines,
    [
      "Saved by build 0.1.0 (0b51ea0), loaded by 0.1.0 (1111111)",
      "Saved from spawn 'all', loaded on 'zaton'",
      "Saved on level zaton (1f2e3d4c5b6a7980), now zaton (0000000000000007)",
      "The game's effects changed: 2 gone (radiation, psy), what named them dropped; 2 added",
    ]
  );
  assert!(!saved.is_provable_by(&current));
}

/// A key space the game no longer has loses every key; one the game added is no difference to the save.
#[test]
fn counts_a_key_space_the_game_lost_and_ignores_one_it_added() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.key_spaces = vec![SaveKeySpace {
    name: "attributes".to_owned(),
    keys: vec!["power".to_owned()],
  }];

  assert_eq!(
    saved.compare(&current),
    [SaveDifference::KeySpace {
      name: "effects".to_owned(),
      missing: vec!["bleeding".to_owned(), "radiation".to_owned(), "psy".to_owned()],
      added: 0,
    }]
  );
}

#[test]
fn lists_a_few_missing_keys_and_counts_the_rest() {
  let difference: SaveDifference = SaveDifference::KeySpace {
    name: "effects".to_owned(),
    missing: (0..8).map(|index| format!("effect_{index}")).collect(),
    added: 0,
  };

  assert_eq!(
    difference.to_string(),
    "The game's effects changed: 8 gone (effect_0, effect_1, effect_2, effect_3, effect_4 and 3 more), what named \
     them dropped"
  );
}

/// A dirty build loads with no difference listed but proves nothing, as two of one commit may differ.
#[test]
fn proves_nothing_from_a_dirty_build() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.build.is_dirty = true;

  assert!(saved.compare(&current).is_empty());
  assert!(!saved.is_provable_by(&current));
}
