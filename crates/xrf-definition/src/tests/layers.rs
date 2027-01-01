//! Repeats and changes of nothing, refused or warned of.

use crate::names::definition_key::DefinitionKey;
use crate::tests::fixtures::{BASE, Loaded, RIFLE, layer, load, load_layers, load_mod, weapon};

#[test]
fn the_later_file_by_path_is_at_fault_for_a_name_declared_twice() {
  for (first, second) in [("a/x.ltx", "a1/x.ltx"), ("a\\x.ltx", "a1\\x.ltx"), ("a.ltx", "B.ltx")] {
    assert_eq!(
      load_layers(&[layer(&[(second, "[weapon.a]\n"), (first, "[weapon.a]\n")])]).lines(),
      [format!(
        "{second}:1: failure: [weapon.a]: is declared already at {first}:1: one file writes a whole definition"
      )]
    );
  }
}

#[test]
fn definitions_mixed_across_files_are_each_taken_from_their_first_file() {
  let loaded: Loaded = load_layers(&[layer(&[
    (
      "a.ltx",
      "[weapon.b]\nrate = 1\n[weapon.a]\nrate = 2\n[weapon.b.fire]\nrate = 3\n",
    ),
    ("b.ltx", "[weapon.c]\nrate = 4\n[weapon.a]\nrate = 5\n"),
    ("c.ltx", "[weapon.b]\nrate = 6\n[weapon.b.sway]\nrate = 7\n"),
  ])]);

  assert_eq!(
    loaded.lines(),
    [
      "b.ltx:3: failure: [weapon.a]: is declared already at a.ltx:3: one file writes a whole definition",
      "c.ltx:1: failure: [weapon.b]: is declared already at a.ltx:1: one file writes a whole definition",
    ]
  );

  for (name, path, value) in [
    ("a", "rate", "2"),
    ("b", "rate", "1"),
    ("b", "fire.rate", "3"),
    ("c", "rate", "4"),
  ] {
    assert_eq!(
      loaded.find(&weapon(name), path).map(|(value, _)| value).as_deref(),
      Some(value),
      "{name} {path}"
    );
  }

  assert_eq!(loaded.find(&weapon("b"), "sway.rate"), None);
}

#[test]
fn a_rewrite_without_the_mark_is_refused_naming_both_files() {
  let loaded: Loaded = load_mod("[weapon.wpn_ak74]\nhud_scale = 2\n\n[weapon.wpn_ak74.sway]\namplitude = 0.1\n");

  assert_eq!(
    loaded.lines(),
    ["mod.ltx:1: failure: [weapon.wpn_ak74]: is declared already at base.ltx:1: mark the header with '!' to change it"]
  );
  assert_eq!(
    loaded.find(&weapon("wpn_ak74"), "hud_scale"),
    Some((String::from("0.5"), String::from("base.ltx:2"))),
    "nothing of it is taken"
  );
  assert_eq!(loaded.find(&weapon("wpn_ak74"), "sway.amplitude"), None);
}

#[test]
fn a_patch_of_what_nothing_declares_is_refused() {
  assert_eq!(
    load_mod("![weapon.wpn_ak47]\nfire.rate = 600\n").lines(),
    [
      "mod.ltx:1: failure: [weapon.wpn_ak47]: patches nothing in the files read with it: nothing declares [weapon.wpn_ak47]; did you mean 'wpn_ak74'?"
    ]
  );
}

#[test]
fn undoing_what_is_not_there_is_a_warning() {
  assert_eq!(
    load_mod("![weapon.wpn_ak74]\n!sway\n<fire.modes = burst\n").lines(),
    [
      "mod.ltx:2: warning: [weapon.wpn_ak74] sway: is not set, so unsetting it changes nothing",
      "mod.ltx:3: warning: [weapon.wpn_ak74] fire.modes: does not hold 'burst', so removing it changes nothing",
    ]
  );
}

#[test]
fn nothing_is_written_twice_in_a_layer() {
  assert_eq!(
    load("[effect.a]\nkind = timed\nkind = instant\n[effect.a]\n").lines(),
    [
      "base.ltx:3: failure: [effect.a] kind: is written already at base.ltx:2",
      "base.ltx:4: failure: [effect.a]: this header is written already at base.ltx:1",
    ]
  );
  assert_eq!(
    load_layers(&[layer(&[
      ("a.ltx", "[effect.a]\nkind = timed\n"),
      ("b.ltx", "[effect.a.changes]\n"),
    ])])
    .lines(),
    ["b.ltx:1: failure: [effect.a]: is declared already at a.ltx:1: one file writes a whole definition"]
  );
  assert_eq!(
    load_layers(&[
      layer(&[(BASE, RIFLE)]),
      layer(&[
        ("a.ltx", "![weapon.wpn_ak74.fire]\nrate = 1\n"),
        ("b.ltx", "![weapon.wpn_ak74]\n!fire.rate\n"),
      ]),
    ])
    .lines(),
    ["b.ltx:2: failure: [weapon.wpn_ak74] fire.rate: is changed already at a.ltx:2"]
  );
}

#[test]
fn records_are_added_by_path_and_line_and_a_list_unset_beside_them_starts_anew() {
  let effect: DefinitionKey = DefinitionKey {
    kind: String::from("effect"),
    name: String::from("a"),
  };

  for (unset, numbers) in [("", [2, 3, 4]), ("!changes\n", [1, 2, 3])] {
    let loaded = load_layers(&[
      layer(&[(BASE, "[effect.a]\nchanges.1 = { amount = 9 }\n")]),
      layer(&[
        ("b.ltx", &format!("![effect.a]\n>changes = {{ amount = 3 }}\n{unset}")),
        (
          "A.ltx",
          "![effect.a]\n>changes = { amount = 1 }\n>changes = { amount = 2 }\n",
        ),
      ]),
    ]);

    assert_eq!(loaded.lines(), Vec::<String>::new());
    assert_eq!(
      numbers.map(|number| loaded
        .find(&effect, &format!("changes.{number}.amount"))
        .map(|(value, _)| value)),
      ["1", "2", "3"].map(|value| Some(String::from(value)))
    );
    assert_eq!(
      loaded
        .find(&effect, "changes.1.amount")
        .is_some_and(|(value, _)| value == "9"),
      unset.is_empty()
    );
  }
}
