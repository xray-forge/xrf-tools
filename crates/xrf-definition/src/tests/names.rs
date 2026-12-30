//! Names in headers, and the names a tree collects.

use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::names::definition_names::DefinitionNames;
use crate::tests::fixtures::{Loaded, RIFLE, load, weapon};

#[test]
fn a_name_ends_at_the_first_part_of_its_kind() {
  let parts: DefinitionKindParts = DefinitionKindParts::default().with("weapon", ["fire", "sway"]);

  assert_eq!(parts.split_name("weapon", "wpn_ak74"), ("wpn_ak74", ""));
  assert_eq!(parts.split_name("weapon", "jup_b32.launcher"), ("jup_b32.launcher", ""));
  assert_eq!(
    parts.split_name("weapon", "jup_b32.launcher.fire.sway"),
    ("jup_b32.launcher", "fire.sway")
  );
}

#[test]
fn a_name_of_an_unknown_kind_is_one_segment() {
  assert_eq!(
    DefinitionKindParts::default().split_name("wepon", "jup_b32.launcher"),
    ("jup_b32", "launcher")
  );
}

#[test]
fn a_tree_collects_a_built_in_name_which_no_file_may_declare() {
  let Loaded { mut tree, mut issues } = load(RIFLE);

  tree.declare_built_in("weapon", ["wpn_knife"]);
  tree.check_built_in("weapon", &mut issues);

  assert!(issues.is_empty());
  assert!(tree.is_declared(&weapon("wpn_knife")));
  assert_eq!(tree.collect_names().ensure_declared(&weapon("wpn_knife")), Ok(()));

  tree.declare_built_in("weapon", ["wpn_ak74"]);
  tree.check_built_in("weapon", &mut issues);

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<_>>(),
    ["base.ltx:1: failure: [weapon.wpn_ak74]: is one the game declares itself: name it otherwise"]
  );
}

#[test]
fn a_tree_collects_its_names_and_tells_the_closest() {
  let names: DefinitionNames = load(RIFLE).tree.collect_names();

  assert_eq!(names.ensure_declared(&weapon("wpn_ak74")), Ok(()));
  assert_eq!(
    names.ensure_declared(&weapon("wpn_ak47")),
    Err(String::from(
      "nothing declares [weapon.wpn_ak47]; did you mean 'wpn_ak74'?"
    ))
  );
}
