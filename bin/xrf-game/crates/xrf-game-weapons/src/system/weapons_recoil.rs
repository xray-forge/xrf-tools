use xrf_random::{RandomAddress, RandomStream};

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::attribute::weapon_modifiers::WeaponModifiers;
use crate::config::camera_recoil::CameraRecoil;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  const RECOIL_DOMAIN: u64 = RandomAddress::domain("weapons.recoil");

  /// Adds the recoil of a shot to the holder's view, from the aiming values while aiming (`on_weapon_shot_start`).
  ///
  /// The climb is as the weapon's modifiers leave it.
  ///
  /// Another weapon starts a new recoil, and the same weapon updates its values. A weapon without modes counts as
  /// single-shot, as X-Ray's `GetCurrentFireMode` returns 1. The draws use the weapon's next stream of the tick.
  pub(crate) fn kick(
    &mut self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    ammo: &AmmoDefinition,
    context: &mut HolderContext<'_>,
  ) {
    let modifiers: WeaponModifiers<'_> = context.get_modifiers(hand.item);
    let camera: CameraRecoil = CameraRecoil {
      dispersion: modifiers.get_current(WeaponAttribute::Recoil, config, hand.is_aiming),
      dispersion_increment: modifiers.get_current(WeaponAttribute::RecoilIncrement, config, hand.is_aiming),
      ..*config.get_recoil(hand.is_aiming)
    };
    let mode: u8 = self.get_item_or_new(hand.item, config).fire_mode;
    let is_single_shot: bool = config.fire_modes.is_empty() || config.get_queue_size(mode) == 1;
    let mut stream: RandomStream = self.next_stream(Self::RECOIL_DOMAIN, hand.item, context.random);
    let recoil: &mut WeaponRecoil = match &mut self.recoil {
      Some(recoil) if recoil.weapon == hand.item => {
        recoil.config = camera;
        recoil
      }
      other => other.insert(WeaponRecoil::new(hand.item, camera)),
    };

    recoil.shot(hand.shots, ammo.camera_dispersion_factor, is_single_shot, &mut stream);
  }

  /// Moves the recoil on by `seconds` and turns the holder's view by its change (`CActor::update_camera`). A finished
  /// recoil is removed.
  pub(crate) fn update_recoil(&mut self, seconds: f32, context: &mut HolderContext<'_>) {
    let Some(recoil) = &mut self.recoil else {
      return;
    };
    let (vertical, horizontal): (f32, f32) = recoil.update(seconds);

    if (vertical != 0.0 || horizontal != 0.0)
      && let Some(view) = &mut context.view
    {
      view.kick(-vertical, -horizontal);
    }

    if !recoil.is_active {
      self.recoil = None;
    }
  }
}
