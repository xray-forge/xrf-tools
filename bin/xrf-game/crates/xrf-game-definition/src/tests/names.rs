//! Definitions whose names hold dots, which group them, and where a name ends and a part begins.

use crate::tests::fixtures::{Loaded, RIFLE, load, load_mod};

#[test]
fn a_name_runs_to_the_first_part_of_its_kind() {
  let loaded: Loaded = load(
    "\
[weapon.jup_b32.launcher]
fire.modes = single

[weapon.jup_b32.launcher.fire]
rate = 60

[weapon.jup_b32]
fire = { rate = 30, modes = single }
on_hit = jup_b32.shock

[effect.jup_b32.shock]
kind = instant

[effect.jup_b32.shock.changes]
1 = { attribute = health, amount = -1 }
",
  );

  assert_eq!(loaded.lines(), Vec::<String>::new());
  assert_eq!(
    loaded.weapons.keys().collect::<Vec<_>>(),
    ["jup_b32", "jup_b32.launcher"]
  );
  assert_eq!(loaded.weapons["jup_b32.launcher"].fire.rate, 60.0);
  assert_eq!(loaded.effects["jup_b32.shock"].changes.len(), 1);
}

#[test]
fn refuses_a_name_that_logic_would_read_as_a_value() {
  let loaded: Loaded = load("[effect.event.shock]\nkind = instant\n\n[effect.events.shock]\nkind = instant\n");

  assert_eq!(
    loaded.lines(),
    [
      "base.ltx:1: failure: [effect.event.shock]: starts with 'fact.', 'event.', 'param.' or 'object.', by which logic \
       reads a value: name it otherwise"
    ]
  );
  assert_eq!(loaded.effects.keys().collect::<Vec<_>>(), ["events.shock"]);
}

#[test]
fn a_reference_names_a_definition_by_its_whole_name() {
  assert_eq!(
    load_mod("[effect.jup_b32.shock]\nkind = instant\n\n![weapon.wpn_ak74]\non_hit = jup_b32.shok\n").lines(),
    [
      "mod.ltx:5: failure: [weapon.wpn_ak74] on_hit: nothing declares [effect.jup_b32.shok]; did you mean \
      'jup_b32.shock'?"
    ]
  );
}

#[test]
fn a_part_misspelt_in_a_header_is_told_as_one() {
  let lines: Vec<String> = load(&format!("{RIFLE}\n[weapon.wpn_ak74.swya]\namplitude = 0.05\n")).lines();

  assert!(
    lines.contains(&String::from(
      "base.ltx:21: warning: [weapon.wpn_ak74.swya]: is a definition of its own beside [weapon.wpn_ak74]; did you mean \
       its field 'sway'?"
    )),
    "{lines:?}"
  );
}
