//! Layers merged into one tree, and what a file that does not parse leaves open.

use crate::tests::fixtures::{Loaded, layer, load_layers, load_mod, weapon};

#[test]
fn a_field_keeps_the_line_that_changed_it_last() {
  let loaded: Loaded = load_mod("![weapon.wpn_ak74]\n>fire.modes = burst\n!hud_scale\n");

  assert_eq!(loaded.lines(), [""; 0]);
  assert!(loaded.tree.is_complete());
  assert_eq!(
    loaded.find(&weapon("wpn_ak74"), "fire.modes"),
    Some((String::from("[single, automatic, burst]"), String::from("mod.ltx:2")))
  );
  assert_eq!(
    loaded.find(&weapon("wpn_ak74"), "fire.rate"),
    Some((String::from("570"), String::from("base.ltx:5")))
  );
  assert_eq!(loaded.find(&weapon("wpn_ak74"), "hud_scale"), None);
}

#[test]
fn a_list_is_read_as_texts_however_it_is_written() {
  let list = |text: &str| -> Vec<String> {
    let loaded: Loaded = load_mod(&format!("![weapon.wpn_ak74]\nfire.modes = {text}\n"));

    loaded
      .tree
      .get(&weapon("wpn_ak74"))
      .expect("the rifle is declared")
      .list_texts("fire.modes")
  };

  assert_eq!(list("single, automatic"), ["single", "automatic"]);
  assert_eq!(list("[single, \"a, b\"]"), ["single", "a, b"]);
  assert_eq!(list("[single, [burst]]"), ["single"]);
  assert!(list("[]").is_empty());
}

#[test]
fn a_tree_with_a_broken_file_is_incomplete_and_hides_what_it_may_miss() {
  let patch: (&str, &str) = ("patch.ltx", "![weapon.wpn_ak74]\ncost = 1\n");
  let broken: Loaded = load_layers(&[layer(&[("broken.ltx", "[weapon.wpn_ak74\n"), patch])]);
  let whole: Loaded = load_layers(&[layer(&[patch])]);

  assert!(!broken.tree.is_complete());
  assert_eq!(
    broken.lines(),
    ["broken.ltx:1: failure: Failed to parse section statement without closing bracket ']'"]
  );
  assert!(whole.tree.is_complete());
  assert_eq!(
    whole.lines(),
    [
      "patch.ltx:1: failure: [weapon.wpn_ak74]: patches nothing in the files read with it: nothing declares \
       [weapon.wpn_ak74]"
    ]
  );
}
