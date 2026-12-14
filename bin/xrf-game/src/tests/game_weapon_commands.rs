//! The `weapon` console command's account of the drawn firearm.

use xrf_game_weapons::{WeaponMotionPlay, WeaponState};

use crate::console::commands::game_weapon_commands::GameWeaponCommands;
use crate::state::game_weapon_frame::GameWeaponFrame;
use crate::tests::fixture_states;

#[test]
fn says_the_drawn_firearms_state_motion_in_milliseconds_rounds_ammo_and_recoil() {
  let mut rifle: GameWeaponFrame = fixture_states::drawn_rifle(Some(-1));

  rifle.now = 1_300_000;
  rifle.dispersion = 1.5_f32.to_radians();
  rifle.recoil = (0.5_f32.to_radians(), (-0.25_f32).to_radians());
  rifle.hand.state = WeaponState::Reload;
  rifle.hand.is_zoomed = true;
  rifle.hand.motion = Some(WeaponMotionPlay {
    alias: String::from("anm_reload"),
    variant: 0,
    started: 1_000_000,
    end: Some(3_500_000),
    state: WeaponState::Reload,
    mark: None,
  });

  assert_eq!(
    GameWeaponCommands::create_lines(&rifle),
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
  let rifle: GameWeaponFrame = GameWeaponFrame {
    ammo: None,
    ..fixture_states::drawn_rifle(None)
  };

  assert_eq!(
    GameWeaponCommands::create_lines(&rifle),
    [
      "wpn_ak74 (item 7) showing",
      "no motion",
      "rounds 27/30, carried 90",
      "ammo none",
      "dispersion 0.00 degrees"
    ]
  );
}
