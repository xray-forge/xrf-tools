//! What is wrong in a weapon's definition, told at its line.

use xrf_game_config::ConfigFile;

use crate::tests::fixtures::{DEFINITIONS, SYSTEM, read_definitions};

/// The issues of the fixtures' definitions with `from` written as `to`.
fn change(from: &str, to: &str) -> Vec<String> {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");

  assert!(DEFINITIONS.contains(from), "{from}");

  read_definitions(&system, &DEFINITIONS.replacen(from, to, 1)).1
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
        "weapons.ltx:7: failure: [weapon.wpn_ak74] fire.modes: '{mode}' is neither 'single', 'automatic' nor a burst \
         of 2 to 127 shots"
      )]
    );
  }
}

#[test]
fn refuses_a_weapon_with_no_ammo_and_ammo_nothing_defines() {
  assert_eq!(
    change("ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] ammo: is missing, so it has nothing to fire"]
  );
  assert_eq!(
    change("ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap", "ammo = ammo_5_45x39_fmg"),
    [
      "weapons.ltx:3: failure: [weapon.wpn_ak74] ammo: nothing declares [ammo.ammo_5_45x39_fmg]; did you \
       mean 'ammo_5_45x39_fmj'?"
    ]
  );
}

#[test]
fn refuses_to_load_a_magazine_a_round_at_a_time() {
  assert_eq!(
    change("fire.rate = 600", "fire.rate = 600\nreload.is_by_round = true"),
    ["weapons.ltx:6: failure: [weapon.wpn_ak74] reload.is_by_round: is for a shotgun, and a magazine is filled whole"]
  );
}
