//! Changes a layer may make to an earlier layer's definitions, and repeats refused inside one layer.

use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::source::definition_layer::DefinitionLayer;
use crate::tests::fixtures::{BASE, Effect, FireMode, Loaded, MOD, RIFLE, Weapon, layer, load, load_layers, load_mod};

#[test]
fn a_patch_sets_unsets_and_edits_lists_and_leaves_the_rest() {
  let loaded: Loaded = load_mod(
    "\
![weapon.wpn_ak74]
fire.rate = 600
!hud_scale
>fire.modes = single
<fire.modes = automatic
",
  );
  let rifle: &Weapon = &loaded.weapons["wpn_ak74"];

  assert!(loaded.issues.is_empty(), "{:?}", loaded.lines());
  assert_eq!(rifle.fire.rate, 600.0);
  assert_eq!(rifle.hud_scale, 1.0, "the default returns");
  assert_eq!(rifle.fire.modes, [FireMode::Single, FireMode::Single]);
  assert!(rifle.on_hit.is_some());
}

#[test]
fn a_patch_replaces_a_numbered_list_by_unsetting_it_first() {
  let loaded: Loaded = load_mod(
    "\
![effect.bleeding.changes]
1.attribute = satiety
1.amount = 1

![effect.bleeding]
!changes
",
  );
  let bleeding: &Effect = &loaded.effects["bleeding"];

  assert!(loaded.issues.is_empty(), "{:?}", loaded.lines());
  assert_eq!(bleeding.changes.len(), 1);
  assert_eq!(bleeding.changes[0].attribute, "satiety");
}

#[test]
fn a_layer_adds_definitions_and_the_last_patch_wins() {
  let patch = |rate: u32| format!("![weapon.wpn_ak74.fire]\nrate = {rate}\n[weapon.wpn_{rate}.fire]\nrate = {rate}\n");
  let loaded: Loaded = load_layers(&[
    layer(&[(BASE, RIFLE)]),
    layer(&[(MOD, &patch(600))]),
    layer(&[("last.ltx", &patch(700))]),
  ]);

  assert!(loaded.issues.is_empty(), "{:?}", loaded.lines());
  assert_eq!(loaded.weapons["wpn_ak74"].fire.rate, 700.0);
  assert_eq!(loaded.weapons.len(), 3);
}

#[test]
fn a_rewrite_without_the_mark_is_refused_naming_both_files() {
  let loaded: Loaded = load_mod("[weapon.wpn_ak74]\nhud_scale = 2\n\n[weapon.wpn_ak74.sway]\namplitude = 0.1\n");

  assert_eq!(
    loaded.lines(),
    ["mod.ltx:1: failure: [weapon.wpn_ak74]: is declared already at base.ltx:1: mark the header with '!' to change it"]
  );
  assert_eq!(loaded.weapons["wpn_ak74"].hud_scale, 0.5, "nothing of it is taken");
  assert_eq!(loaded.weapons["wpn_ak74"].sway, None);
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
fn a_value_a_patch_gives_is_told_at_the_patch() {
  assert_eq!(
    load_mod("![weapon.wpn_ak74.fire]\nrate = fast\n").lines(),
    ["mod.ltx:2: failure: [weapon.wpn_ak74] fire.rate: 'fast' is no number"]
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
fn the_order_of_a_layers_files_changes_nothing() {
  let files: [(&str, &str); 3] = [
    ("a.ltx", "![weapon.wpn_new]\n>fire.modes = automatic\n"),
    ("b.ltx", "[weapon.wpn_new.fire]\nrate = 1\nmodes = single\n"),
    ("c.ltx", "![weapon.wpn_new]\nfire.rate = 2\n"),
  ];
  let read = |order: [usize; 3]| {
    let files: DefinitionLayer = layer(&order.map(|index| files[index]));
    let loaded: Loaded = load_layers(&[files]);

    assert!(loaded.issues.is_empty(), "{:?}", loaded.lines());
    loaded.weapons
  };

  assert_eq!(read([0, 1, 2])["wpn_new"].fire.rate, 2.0);
  assert_eq!(read([0, 1, 2]), read([2, 1, 0]));
}

#[test]
fn a_fingerprint_changes_with_what_a_definition_says_and_not_with_how_it_is_written() {
  let fingerprint = |layers: &[&str]| -> u64 {
    let layers: Vec<DefinitionLayer> = layers.iter().map(|text| layer(&[(BASE, text)])).collect();

    DefinitionLoader::new(DefinitionKinds::default().with::<Weapon>(), &layers)
      .find_fingerprint::<Weapon>("wpn_ak74")
      .expect("a definition")
  };
  let written: u64 = fingerprint(&["[weapon.wpn_ak74]\nhud_scale = 0.5\nfire.rate = 570\n"]);

  assert_eq!(
    fingerprint(&["; a rifle\n[weapon.wpn_ak74.fire]\nrate = 570\n\n[weapon.wpn_ak74]\nhud_scale = 0.5\n"]),
    written
  );
  assert_ne!(
    fingerprint(&[
      "[weapon.wpn_ak74]\nhud_scale = 0.5\nfire.rate = 570\n",
      "![weapon.wpn_ak74]\nfire.rate = 600\n"
    ]),
    written
  );
}

#[test]
fn what_a_patch_takes_away_is_told_at_the_patch() {
  assert_eq!(
    load_mod("![weapon.wpn_ak74]\n!fire.rate\n").lines(),
    ["mod.ltx:2: failure: [weapon.wpn_ak74] fire.rate: is missing, as this line takes it away"]
  );
  assert_eq!(
    load_mod("![weapon.wpn_ak74]\n!fire\nfire.modes = single\n").lines(),
    ["mod.ltx:2: failure: [weapon.wpn_ak74] fire.rate: is missing, as this line takes it away"]
  );
  assert_eq!(
    load_mod("![effect.bleeding]\nchanges.1 = { attribute = power }\n").lines(),
    ["mod.ltx:2: failure: [effect.bleeding] changes.1.amount: is missing, as this line takes it away"]
  );
  assert_eq!(
    load_mod("![effect.bleeding]\n!changes.1\n").lines(),
    [
      "mod.ltx:2: failure: [effect.bleeding] changes.2: the list has no 1, as this line takes it away: number its \
       records from 1 with no gap"
    ]
  );
}

#[test]
fn a_layer_deletes_a_definition_and_may_write_it_anew() {
  let loaded: Loaded = load_mod("!![effect.burning]\n!![effect.bleeding]\n[effect.bleeding]\nkind = instant\n");

  assert_eq!(loaded.lines(), [""; 0]);
  assert_eq!(loaded.effects.keys().collect::<Vec<_>>(), ["bleeding"]);
  assert!(
    loaded.effects["bleeding"].changes.is_empty(),
    "nothing of the old one is left"
  );
}

#[test]
fn what_uses_a_deleted_definition_is_told_who_deleted_it() {
  let loaded: Loaded = load_layers(&[
    layer(&[(BASE, RIFLE)]),
    layer(&[(MOD, "!![effect.bleeding]\n!![effect.burning]\n!![effect.brning]\n")]),
    layer(&[("last.ltx", "![effect.burning]\nkind = timed\n!![effect.bleeding]\n")]),
  ]);

  assert_eq!(
    loaded.lines(),
    [
      "base.ltx:3: failure: [weapon.wpn_ak74] on_hit: nothing declares [effect.bleeding], as mod.ltx:1 deletes it",
      "last.ltx:1: warning: [effect.burning]: patches nothing in the files read with it: nothing declares [effect.burning], as mod.ltx:2 deletes it",
      "last.ltx:3: warning: [effect.bleeding]: deletes nothing: nothing declares [effect.bleeding], as mod.ltx:1 deletes it",
      "mod.ltx:3: warning: [effect.brning]: deletes nothing: no earlier layer declares [effect.brning]",
    ]
  );
  assert_eq!(
    load_mod("!![effect.burning]\nkind = timed\n").lines(),
    ["mod.ltx:2: failure: [effect.burning] kind: stands under a header that deletes the definition"]
  );
  assert_eq!(
    load_mod("!![weapon.wpn_ak74.fire]\n").lines(),
    [
      "mod.ltx:1: failure: [weapon.wpn_ak74.fire]: only a whole definition is deleted: unset a part of one in a patch, \
       as '!fire'"
    ]
  );
}
