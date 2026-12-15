//! The `weapon` console read's account of the drawn firearm.

use xrf_game_state::fixtures::fixture_states;
use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::{WeaponMotionPlay, WeaponState};

use crate::read::weapon::game_weapon_report::GameWeaponReport;

#[test]
fn says_the_drawn_firearms_state_motion_in_milliseconds_rounds_ammo_and_recoil() {
  let mut hand: GameHandFrame = fixture_states::drawn_rifle();

  hand.now = 1_300_000;
  hand.dispersion = 1.5_f32.to_radians();
  hand.hand.state = WeaponState::Reload;
  hand.hand.is_zoomed = true;
  hand.hand.motion = Some(WeaponMotionPlay {
    alias: String::from("anm_reload"),
    variant: 0,
    started: 1_000_000,
    end: Some(3_500_000),
    state: WeaponState::Reload,
    mark: None,
  });

  let report: GameWeaponReport = GameWeaponReport {
    hand,
    weapon: fixture_states::loaded_rifle(Some(-1)),
    recoil: (0.5_f32.to_radians(), (-0.25_f32).to_radians()),
  };

  assert_eq!(
    report.describe(),
    [
      "wpn_ak74 (item 7) reload, aimed",
      "motion anm_reload 300 of 2500 ms",
      "rounds 27/30, carried 90, fire mode A",
      "ammo ammo_5.45x39_fmj",
      "dispersion 1.50 degrees",
      "recoil 0.50 degrees up, -0.25 aside"
    ]
  );
}

#[test]
fn says_no_motion_or_ammo_and_leaves_the_fire_mode_out_of_a_weapon_without_modes() {
  let report: GameWeaponReport = GameWeaponReport {
    hand: fixture_states::drawn_rifle(),
    weapon: GameWeaponModel {
      ammo: None,
      ..fixture_states::loaded_rifle(None)
    },
    recoil: (0.0, 0.0),
  };

  assert_eq!(
    report.describe(),
    [
      "wpn_ak74 (item 7) showing",
      "no motion",
      "rounds 27/30, carried 90",
      "ammo none",
      "dispersion 0.00 degrees"
    ]
  );
}
