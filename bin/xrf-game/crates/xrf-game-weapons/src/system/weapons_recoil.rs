use xrf_random::{RandomAddress, RandomStream};

use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_config::WeaponConfig;
use crate::shot::shot_values::ShotValues;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  const RECOIL_DOMAIN: u64 = RandomAddress::domain("weapons.recoil");

  /// Adds the recoil of a shot to the holder's view, from the aiming values while aiming (`on_weapon_shot_start`).
  ///
  /// The climb is as `values` weigh it.
  ///
  /// Another weapon starts a new recoil, and the same weapon updates its values. The draws use the weapon's next stream
  /// of the tick.
  pub(crate) fn kick(
    &mut self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    values: &ShotValues,
    context: &mut HolderContext<'_>,
  ) {
    let camera: CameraRecoil = CameraRecoil {
      dispersion: values.climb.current,
      dispersion_increment: values.climb_increment.current,
      ..*config.get_recoil(hand.is_aiming)
    };
    let is_single_shot: bool = self.get_queue_size(hand, config) == 1;
    let mut stream: RandomStream = self.next_stream(Self::RECOIL_DOMAIN, hand.item, context.random);
    let recoil: &mut WeaponRecoil = match &mut self.row.recoil {
      Some(recoil) if recoil.weapon == hand.item => {
        recoil.config = camera;
        recoil
      }
      other => other.insert(WeaponRecoil::new(hand.item, camera)),
    };

    recoil.shot(hand.shots, is_single_shot, &mut stream);
  }

  /// Moves the recoil on by `seconds` and turns the holder's view by its change (`CActor::update_camera`). A finished
  /// recoil is removed.
  pub(crate) fn update_recoil(&mut self, seconds: f32, context: &mut HolderContext<'_>) {
    let Some(recoil) = &mut self.row.recoil else {
      return;
    };
    let (vertical, horizontal): (f32, f32) = recoil.update(seconds);

    if (vertical != 0.0 || horizontal != 0.0)
      && let Some(view) = &mut context.view
    {
      view.kick(-vertical, -horizontal);
    }

    if !recoil.is_active {
      self.row.recoil = None;
    }
  }
}
