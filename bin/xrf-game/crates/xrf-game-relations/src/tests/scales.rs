use crate::table::relation_definitions::RelationDefinitions;
use crate::tests::fixtures::{SCALES, declare, load};

#[test]
fn cuts_each_kind_by_its_own_levels_which_begin_at_their_number() {
  let definitions: RelationDefinitions = declare(&["[faction.a]\nregards.a = -401\n\
     [faction.b]\nregards = { a = -400, b = 499.5 }\n\
     [faction.c]\nregards = { a = 500, b = -1e9 }\n\
     [species.a]\nregards.a = -1.5\n\
     [species.b]\nregards = { a = -1, b = 500 }\n"]);
  let factions = |holder, target| {
    definitions
      .factions
      .find(holder, target)
      .expect("a relation")
      .level
      .name
      .as_str()
  };
  let species = |holder, target| {
    definitions
      .species
      .find(holder, target)
      .expect("a relation")
      .level
      .name
      .as_str()
  };

  assert_eq!(factions("a", "a"), "enemy");
  assert_eq!(factions("b", "a"), "neutral");
  assert_eq!(factions("b", "b"), "neutral");
  assert_eq!(factions("c", "a"), "friend");
  assert_eq!(factions("c", "b"), "enemy");
  assert_eq!(species("a", "a"), "worst_enemy");
  assert_eq!(species("b", "a"), "enemy");
  assert_eq!(species("b", "b"), "friend");
}

#[test]
fn refuses_levels_that_do_not_cut_every_number_once_or_grow_less_friendly() {
  for (levels, expected) in [
    (
      "",
      "1: failure: [relation_scale.faction] levels: has none: give it at least one",
    ),
    (
      "levels.enemy = { from = -1000, attitude = hostile }\nlevels.friend = { from = 0, attitude = friendly }\n",
      "2: failure: [relation_scale.faction] levels.enemy.from: begins the lowest level, which takes every number below \
       the next: leave it out",
    ),
    (
      "levels.enemy = { attitude = hostile }\nlevels.neutral = { attitude = neutral }\n",
      "3: failure: [relation_scale.faction] levels.neutral: begins where 'levels.enemy' does: give each level a \
       'from' of its own, and the lowest none",
    ),
    (
      "levels.enemy = { attitude = hostile }\nlevels.neutral = { from = 0, attitude = neutral }\n\
       levels.friend = { from = 0, attitude = friendly }\n",
      "3: failure: [relation_scale.faction] levels.neutral: begins where 'levels.friend' does: give each level a \
       'from' of its own, and the lowest none",
    ),
    (
      "levels.friend = { attitude = friendly }\nlevels.enemy = { from = 500, attitude = hostile }\n",
      "3: failure: [relation_scale.faction] levels.enemy.attitude: is worse than that of 'levels.friend' below it: a \
       higher number is never less friendly",
    ),
  ] {
    let (_, issues) = load(&[&format!("[relation_scale.faction]\n{levels}")]);

    assert_eq!(issues, [format!("relations.ltx:{expected}")]);
  }
}

#[test]
fn needs_a_scale_only_for_a_kind_that_is_declared() {
  assert_eq!(load(&[""]), (RelationDefinitions::default(), Vec::new()));
  assert_eq!(
    load(&["[faction.b]\n[faction.a]\n"]).1,
    ["relations.ltx:2: failure: [faction.a]: its relations have no levels: nothing declares [relation_scale.faction]"]
  );
}

#[test]
fn warns_of_a_scale_that_nothing_reads() {
  let (_, issues) = load(&[
    SCALES,
    "[relation_scale.factions]\nlevels.enemy = { attitude = hostile }\n",
  ]);

  assert_eq!(
    issues,
    ["relations.ltx:1: warning: [relation_scale.factions]: nothing reads it: a scale is 'faction' or 'species'"]
  );
}
