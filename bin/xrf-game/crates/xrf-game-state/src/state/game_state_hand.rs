use std::sync::Arc;

use xrf_game_inventory::ItemAppearance;
use xrf_game_objects::{ObjectId, ObjectMagazine, ObjectRegistry};
use xrf_game_weapons::{
  ActiveSight, WeaponConfig, WeaponConfigKey, WeaponConfigs, WeaponHand, WeaponHandThrow, WeaponHolder, WeaponState,
  WeaponThrowCharge, Weapons,
};

use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_state::GameState;

impl GameState {
  /// Returns the player's drawn weapon for a frame, with the weapons system's clock and the player's dispersion;
  /// `None` without one.
  pub fn get_hand_frame(&self) -> Option<GameHandFrame> {
    let holder: &WeaponHolder = self.world.stores.weapons.holders.get(self.world.player)?;
    let hand: &WeaponHand = holder.hand.as_ref()?;

    let config: WeaponConfigKey = self.get_hand_config_key(hand);

    Some(GameHandFrame {
      hand: hand.clone(),
      appearance: self.find_hand_appearance(hand),
      now: self.world.stores.weapons.now,
      dispersion: holder.dispersion.current,
      sight: self.find_sight(hand, &config),
      throw_charge: self.find_throw_charge(hand, &config),
      config,
    })
  }

  /// Names the values of the attack that the firearm in `hand` is in.
  pub(crate) fn get_hand_config_key(&self, hand: &WeaponHand) -> WeaponConfigKey {
    let objects: &ObjectRegistry = &self.world.objects;

    Weapons::get_config_key(
      &self.static_data.weapons,
      hand,
      objects,
      &self.get_inventory().list_fitted(objects, hand.item),
    )
  }

  /// Returns what the model of the firearm in `hand` shows. While a reload loads it, the round is in the holder's
  /// hands, so the model shows it.
  fn find_hand_appearance(&self, hand: &WeaponHand) -> Option<Arc<ItemAppearance>> {
    let loading: Option<ObjectMagazine> = (hand.state == WeaponState::Reload).then(|| hand.get_magazine());

    self
      .get_inventory()
      .find_appearance_loading(&self.world.objects, hand.item, loading)
  }

  /// Returns the charge, from 0 to 1, of the throw that `hand` holds back; `None` when it holds none.
  fn find_throw_charge(&self, hand: &WeaponHand, key: &WeaponConfigKey) -> Option<f32> {
    let throw: WeaponHandThrow = hand.throw.filter(|throw| throw.is_held)?;
    let charge: WeaponThrowCharge = self.static_data.weapons.find(key)?.throw?.charge?;

    Some(charge.get_share(throw.speed))
  }

  /// Returns the sight of the firearm in `hand`, in the attack of `key`; `None` for one that has none.
  fn find_sight(&self, hand: &WeaponHand, key: &WeaponConfigKey) -> Option<ActiveSight> {
    let configs: &WeaponConfigs = &self.static_data.weapons;
    let config: &WeaponConfig = configs.find(key)?;
    let objects: &ObjectRegistry = &self.world.objects;
    let fitted: Vec<ObjectId> = hand
      .get_fitted_item()
      .map(|item| self.get_inventory().list_fitted(objects, item))
      .unwrap_or_default();
    let (item, sight) = Weapons::find_sight(configs, config, objects, &fitted)?;

    Some(ActiveSight {
      sight: *sight,
      item,
      magnification: sight.get_magnification(hand.zoom.get_steps_out(item)),
      raise_time: config.aim_hands_time,
    })
  }
}
