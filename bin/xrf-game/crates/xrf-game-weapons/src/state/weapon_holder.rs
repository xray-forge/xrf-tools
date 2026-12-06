use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_dispersion::WeaponDispersion;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_intent::WeaponIntent;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::weapon_shooter::WeaponShooter;

/// A creature that holds firearms, as `CInventoryOwner` and `CWeapon`'s parent state let any of them fire: the firearm
/// it has drawn, its dispersion, the eye's forward at the last step, its recoil, how it moves and aims, which of a
/// weapon's hit powers its shots carry, and the commands taken since the last step. The player is one holder among
/// others.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponHolder {
  /// `None` with empty hands, another item in hand, or while one shows after the last hid.
  pub hand: Option<WeaponHand>,
  /// The crosshair's eased dispersion and the holder's own share, in radians.
  pub dispersion: WeaponDispersion,
  /// The eye's forward at the last step, from which the view's turning is measured.
  pub view: Vec3,
  /// The camera recoil while its shots climb or relax; only a holder with a view of its own kicks.
  pub recoil: Option<WeaponRecoil>,
  /// How it moves and where it aims this step, its controller's and body's.
  pub shooter: WeaponShooter,
  pub difficulty: WeaponDifficulty,
  /// Commands taken since the last step, taken in order by the next.
  pub requests: Vec<WeaponCommand>,
}

impl WeaponHolder {
  /// A holder with empty hands hitting at `difficulty`'s power, standing at the origin looking along `+z`.
  pub fn new(difficulty: WeaponDifficulty) -> Self {
    let shooter: WeaponShooter = WeaponShooter::default();

    Self {
      hand: None,
      dispersion: WeaponDispersion::default(),
      view: shooter.aim.direction,
      recoil: None,
      shooter,
      difficulty,
      requests: Vec::new(),
    }
  }

  /// Takes what its controller asks this tick: aiming where it says, standing still, and its command for the step.
  pub fn take_intent(&mut self, intent: &WeaponIntent) {
    self.shooter = WeaponShooter {
      aim: intent.aim,
      ..WeaponShooter::default()
    };
    self.requests.extend(intent.command);
  }
}

impl StateDigest for WeaponHolder {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      hand,
      dispersion,
      view,
      recoil,
      shooter,
      difficulty,
      requests,
    } = self;

    hand.digest(hasher);
    dispersion.digest(hasher);
    view.digest(hasher);
    recoil.digest(hasher);
    shooter.digest(hasher);
    difficulty.digest(hasher);
    requests.digest(hasher);
  }
}
