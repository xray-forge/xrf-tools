use crate::tests::sample;
use crate::{SaveDifference, SaveOrigin};

#[test]
fn finds_no_difference_from_the_same_origin_and_proves_it() {
  let origin: SaveOrigin = sample::origin();

  assert!(origin.compare(&origin).is_empty());
  assert!(origin.is_provable_by(&origin));
}

#[test]
fn lists_every_difference_in_order() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.build.commit = Some("1111111aaaa".to_owned());
  current.spawn = "shore".to_owned();
  current.level.identity = 7;
  current.key_spaces[0] = sample::space("effects", &["bleeding", "burning", "shock"]);
  current.key_spaces[0].entries[0].fingerprint = Some(1);

  let differences: Vec<SaveDifference> = saved.compare(&current);
  let lines: Vec<String> = differences.iter().map(ToString::to_string).collect();

  assert_eq!(
    lines,
    [
      "Saved by build 0.1.0 (0b51ea0), loaded by 0.1.0 (1111111)",
      "Saved from spawn 'all' (00000000-0000-0000-0000-000000000001), loaded on 'shore' \
       (00000000-0000-0000-0000-000000000001)",
      "Saved on level shore (1f2e3d4c5b6a7980), now shore (0000000000000007)",
      "The game's effects changed: 2 gone (radiation, psy), what named them dropped; 1 changed (bleeding); 2 \
       added",
    ]
  );
  assert_eq!(
    SaveOrigin::list_changes(&differences)
      .iter("effects")
      .collect::<Vec<_>>(),
    ["bleeding"]
  );
  assert!(!saved.is_provable_by(&current));
}

#[test]
fn counts_a_key_space_the_game_lost_and_ignores_one_it_added() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.key_spaces = vec![sample::space("attributes", &["power"])];

  assert_eq!(
    saved.compare(&current),
    [SaveDifference::KeySpace {
      name: "effects".to_owned(),
      missing: vec!["bleeding".to_owned(), "radiation".to_owned(), "psy".to_owned()],
      changed: Vec::new(),
      added: 0,
    }]
  );
}

#[test]
fn lists_a_few_missing_keys_and_counts_the_rest() {
  let difference: SaveDifference = SaveDifference::KeySpace {
    name: "effects".to_owned(),
    missing: (0..8).map(|index| format!("effect_{index}")).collect(),
    changed: Vec::new(),
    added: 0,
  };

  assert_eq!(
    difference.to_string(),
    "The game's effects changed: 8 gone (effect_0, effect_1, effect_2, effect_3, effect_4 and 3 more), what named \
     them dropped"
  );
}

#[test]
fn proves_nothing_from_a_dirty_build() {
  let saved: SaveOrigin = sample::origin();
  let mut current: SaveOrigin = sample::origin();

  current.build.is_dirty = true;

  assert!(saved.compare(&current).is_empty());
  assert!(!saved.is_provable_by(&current));
}
