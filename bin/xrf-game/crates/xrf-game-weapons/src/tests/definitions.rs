//! Issues in weapon definitions, reported at their lines.

use crate::tests::fixtures::{DEFINITIONS, read_definitions};

fn change(from: &str, to: &str) -> Vec<String> {
  assert!(DEFINITIONS.contains(from), "{from}");

  read_definitions(&DEFINITIONS.replacen(from, to, 1)).1
}

#[test]
fn refuses_a_mode_of_no_shots_and_a_burst_of_one() {
  for mode in ["0", "1", "auto"] {
    assert_eq!(
      change(
        "fire.modes = single, 3, automatic",
        &format!("fire.modes = single, {mode}")
      ),
      [format!(
        "weapons.ltx:7: failure: [weapon.wpn_ak74] fire.modes: '{mode}' is neither 'single', 'automatic' nor a \
         number of shots from 2 to 127"
      )]
    );
  }
}

#[test]
fn refuses_a_weapon_with_no_ammo_and_ammo_that_is_undeclared_or_no_ammo() {
  assert_eq!(
    change("ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] ammo: is missing, so it has nothing to fire"]
  );
  assert_eq!(
    change("ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap", "ammo = ammo_5_45x39_fmg"),
    [
      "weapons.ltx:3: failure: [weapon.wpn_ak74] ammo: nothing declares [entity.ammo_5_45x39_fmg]; did you \
       mean 'ammo_5_45x39_fmj'?"
    ]
  );
  assert_eq!(
    change("ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap", "ammo = wpn_ak74"),
    ["weapons.ltx:3: failure: [weapon.wpn_ak74] ammo: names 'wpn_ak74', an entity without rounds"]
  );
}

#[test]
fn refuses_to_load_a_magazine_a_round_at_a_time() {
  assert_eq!(
    change("fire.rate = 600", "fire.rate = 600\nreload.is_by_round = true"),
    ["weapons.ltx:6: failure: [weapon.wpn_ak74] reload.is_by_round: is for a shotgun, and a magazine is filled whole"]
  );
}

#[test]
fn refuses_a_hud_nothing_defines_and_a_layer_with_nothing_to_play() {
  assert_eq!(
    change("hud = wpn_ak74_hud", "hud = wpn_ak47_hud"),
    [
      "weapons.ltx:32: failure: [weapon.wpn_ak74] hud: nothing declares [weapon_hud.wpn_ak47_hud]; did you mean \
       'wpn_ak74_hud'?"
    ]
  );
  assert_eq!(
    change("sounds.shot.2.files = weapons\\ak74_tail\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] sounds.shot.2.files: is missing, so the layer has nothing to play"]
  );
}
