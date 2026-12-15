use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopModelRead, LoopStepper};
use xrf_game_state::{GameHandFrame, GameState, GameWeaponModelRead};
use xrf_game_weapons::WeaponHolder;

use crate::read::game_read::GameRead;
use crate::read::weapon::game_weapon_report::GameWeaponReport;

/// `weapon` read: the player's drawn firearm as the frame and the HUD's model show it, with the recoil playing; `None`
/// with no firearm drawn. It reads the player's own rows and boxes alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameWeaponRead;

impl GameRead for GameWeaponRead {
  type Report = Option<GameWeaponReport>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Option<GameWeaponReport> {
    let state: &GameState = stepper.get_state();
    let hand: GameHandFrame = state.get_hand_frame()?;
    let holder: &WeaponHolder = state.world.stores.weapons.holders.get(state.world.player)?;

    Some(GameWeaponReport {
      recoil: holder
        .recoil
        .filter(|recoil| recoil.weapon == hand.hand.item)
        .map_or((0.0, 0.0), |recoil| (recoil.vertical, recoil.horizontal)),
      weapon: GameWeaponModelRead.build(state)?,
      hand,
    })
  }

  fn describe(report: Option<GameWeaponReport>) -> ConsoleAnswer {
    match report {
      Some(report) => ConsoleAnswer::succeed(report.describe()),
      None => ConsoleAnswer::fail("The player has no firearm drawn: take one with 'inventory wield <slot>'"),
    }
  }
}
