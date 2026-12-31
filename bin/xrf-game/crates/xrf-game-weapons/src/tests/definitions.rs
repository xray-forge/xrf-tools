//! Issues in weapon definitions, reported at their lines.

use crate::tests::fixtures::{DEFINITIONS, read_definitions};

/// Lists the failures as [`change`] does, without their lines.
fn list(from: &str, to: &str) -> Vec<String> {
  change(from, to)
    .into_iter()
    .map(|failure| String::from(failure.split_once("failure: ").expect("a failure").1))
    .collect()
}

fn change(from: &str, to: &str) -> Vec<String> {
  assert!(DEFINITIONS.contains(from), "{from}");

  read_definitions(&DEFINITIONS.replacen(from, to, 1)).1
}

#[test]
fn refuses_a_mode_of_no_shots_and_a_burst_of_one() {
  for mode in ["0", "1", "auto"] {
    assert_eq!(
      change(
        "gun.fire.modes = single, 3, automatic",
        &format!("gun.fire.modes = single, {mode}")
      ),
      [format!(
        "weapons.ltx:6: failure: [weapon.wpn_ak74] gun.fire.modes: '{mode}' is neither 'single', 'automatic' nor a \
         number of shots from 2 to 127"
      )]
    );
  }
}

#[test]
fn refuses_a_weapon_with_no_ammo_and_ammo_that_is_undeclared_or_no_ammo() {
  assert_eq!(
    change("gun.ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] gun.ammo: is missing, so it has nothing to fire"]
  );
  assert_eq!(
    change(
      "gun.ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap",
      "gun.ammo = ammo_5_45x39_fmg"
    ),
    [
      "weapons.ltx:2: failure: [weapon.wpn_ak74] gun.ammo: nothing declares [entity.ammo_5_45x39_fmg]; did you \
       mean 'ammo_5_45x39_fmj'?"
    ]
  );
  assert_eq!(
    change("gun.ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap", "gun.ammo = wpn_ak74"),
    ["weapons.ltx:2: failure: [weapon.wpn_ak74] gun.ammo: names 'wpn_ak74', an entity without rounds"]
  );
}

#[test]
fn refuses_a_weapon_without_a_fire_mode_and_a_close_after_one_round_of_what_is_filled_at_once() {
  assert_eq!(
    change("gun.fire.modes = single, 3, automatic\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] gun.fire.modes: is missing, so a pull of the trigger fires nothing"]
  );
  assert_eq!(
    change(
      "gun.fire.rate = 600",
      "gun.fire.rate = 600\ngun.reload.is_empty_close = true"
    ),
    [
      "weapons.ltx:5: failure: [weapon.wpn_ak74] gun.reload.is_empty_close: is for a weapon that loads one round at a \
       time, by `is_by_round`"
    ]
  );
}

#[test]
fn refuses_a_hud_and_a_sound_that_nothing_defines() {
  assert_eq!(
    change("hud = wpn_ak74_hud", "hud = wpn_ak47_hud"),
    [
      "weapons.ltx:31: failure: [weapon.wpn_ak74] hud: nothing declares [weapon_hud.wpn_ak47_hud]; did you mean \
       'wpn_ak74_hud'?"
    ]
  );
  assert_eq!(
    change("sounds.shot = ak74_shot", "sounds.shot = ak74_shoot"),
    [
      "weapons.ltx:43: failure: [weapon.wpn_ak74] sounds.shot: nothing declares [sound.ak74_shoot]; did you mean \
       'ak74_shot'?"
    ]
  );
}

#[test]
fn refuses_a_weapon_that_lacks_what_its_rounds_need_to_leave_and_a_projectile_that_never_flies() {
  let line = |text: &str| -> usize {
    let before: &str = DEFINITIONS.split(text).next().expect("the text before");

    before.lines().count() + 1
  };

  assert_eq!(
    change("gun.launch.speed = 32\ngun.launch.is_drop_compensated = true\n", ""),
    [format!(
      "weapons.ltx:{}: failure: [weapon.wpn_rg6] gun.launch: is missing, and 'ammo_vog' launches a projectile",
      line("[weapon.wpn_rg6]")
    )]
  );
  assert_eq!(
    change("gun.ammo = ammo_vog\n", "gun.ammo = ammo_vog, ammo_5_45x39_fmj\n"),
    [format!(
      "weapons.ltx:{}: failure: [weapon.wpn_rg6] gun.bullet: is missing, and 'ammo_5_45x39_fmj' fires bullets",
      line("[weapon.wpn_rg6]")
    )]
  );
  assert_eq!(
    change("projectile = vog", "projectile = wpn_ak74"),
    [format!(
      "weapons.ltx:{}: failure: [ammo.ammo_vog] projectile: names 'wpn_ak74', an entity that never flies",
      line("projectile = vog")
    )]
  );
}

#[test]
fn refuses_a_weapon_of_an_entity_without_a_hud_and_a_second_attack_with_another() {
  assert_eq!(
    change(
      "hud = wpn_ak74_hud\nhud_field_of_view = 50\n",
      "hud_field_of_view = 50\n"
    )
    .len(),
    1
  );

  let failures: Vec<String> = change("[weapon.underbarrel]\n", "[weapon.underbarrel]\nsecondary = wpn_ak74\n");

  assert_eq!(failures.len(), 1, "{failures:?}");
  assert!(
    failures[0].ends_with(
      "[weapon.underbarrel] secondary: is on a weapon that is a second attack itself, so nobody would reach it"
    ),
    "{failures:?}"
  );
}

#[test]
fn refuses_a_gun_without_what_a_shot_needs() {
  assert_eq!(
    change("gun.magazine_size = 30\n", ""),
    ["weapons.ltx:2: failure: [weapon.wpn_ak74] gun.magazine_size: is missing"]
  );
  assert_eq!(
    change("gun.wear.first_shot = 0.001\n", ""),
    ["weapons.ltx:1: failure: [weapon.wpn_ak74] gun.wear.first_shot: is missing"]
  );
}

#[test]
fn refuses_a_throw_that_gains_no_speed_one_that_is_a_second_attack_or_has_one_and_one_of_what_never_flies() {
  assert_eq!(
    list("throw.charge.full_speed = 30", "throw.charge.full_speed = 10"),
    ["[weapon.grenade_f1] throw.charge.full_speed: is not above the start speed, 10"]
  );
  assert_eq!(
    list("secondary = underbarrel\n", "secondary = grenade_f1\n"),
    ["[weapon.grenade_f1] throw: is of a second attack, which stays on its weapon"]
  );
  assert_eq!(
    list("throw.speed = 25\n", "throw.speed = 25\nsecondary = underbarrel\n"),
    ["[weapon.grenade_f1] secondary: is of a weapon that is thrown, which has one attack"]
  );
  assert_eq!(
    list(
      "[weapon.bolt]\n",
      "[weapon.vog]\nhud = bolt_hud\nthrow.speed = 5\n\n[weapon.wpn_none]\n"
    ),
    ["[weapon.wpn_none] throw: is of 'wpn_none', an entity that never flies"]
  );
}

#[test]
fn refuses_a_weapon_with_no_way_to_attack_or_with_two_and_a_strike_that_reaches_nothing() {
  assert_eq!(
    list("throw.speed = 20\nthrow.is_unlimited = true\n", ""),
    ["[weapon.bolt] gun: is missing, and so are `throw` and `strike`, so it has no attack"]
  );
  assert_eq!(
    list(
      "throw.speed = 20\n",
      "throw.speed = 20\nstrike.hit.damage_type = cut\nstrike.hit.power = 1\n\
       strike.hit.impulse = 0\nstrike.hit.direction = 0, 0, 1\nstrike.reach.distance = 1\n"
    ),
    ["[weapon.bolt] strike: is beside `throw`, and a weapon attacks in one way"]
  );
  assert_eq!(
    list("strike.reach.max_yaw = 0.4\n", "strike.reach.max_yaw = -0.5\n"),
    ["[weapon.wpn_knife] strike.reach.max_yaw: is below the least, so the strike reaches nothing"]
  );
}
