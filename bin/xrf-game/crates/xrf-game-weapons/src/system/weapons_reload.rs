use xrf_game_objects::ObjectWeapon;

use crate::config::weapon_config::WeaponConfig;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Starts a reload after lowering the weapon from the sights (`Reload`, `TryReload`). A weapon that loads single
  /// cartridges opens if it has room and a cartridge to load.
  pub(crate) fn reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if config.is_reload_by_round {
      let rounds: u16 = Self::get_rounds(context.objects, hand);

      if rounds >= config.magazine_size || self.find_reload_type(hand, config, context).is_none() {
        if hand.state != WeaponState::Idle {
          self.switch_state(hand, WeaponState::Idle, context);
        }

        return;
      }

      self.lower_sights(hand, config, context);
      hand.reload_stage = WeaponReloadStage::Open;
      self.switch_state(hand, WeaponState::Reload, context);

      return;
    }

    self.lower_sights(hand, config, context);
    self.try_reload(hand, config, context);
  }

  /// Starts a reload with the next ammo type that the holder carries a box of (`kWPN_NEXT`, `SwitchAmmoType`).
  ///
  /// A full tube takes no other type, and no later reload does because of this.
  pub(crate) fn switch_ammo_type(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let count: usize = config.ammo_classes.len();
    let loaded: usize = usize::from(Self::get_ammo_type(context.objects, hand));
    let Some(next) = (1..count)
      .map(|offset| (loaded + offset) % count)
      .filter_map(|index| u8::try_from(index).ok())
      .find(|index| Self::find_box(context, config, *index).is_some())
    else {
      return;
    };

    hand.next_ammo_type = Some(next);
    self.reload(hand, config, context);

    if hand.state != WeaponState::Reload {
      hand.next_ammo_type = None;
    }
  }

  /// Starts a reload where one is possible, else idles the weapon (`TryReload`).
  ///
  /// A reload needs a jam over loaded rounds, or a type that [`Self::find_reload_type`] finds.
  fn try_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let is_jam_cleared: bool = self.is_misfired(hand) && Self::get_rounds(context.objects, hand) > 0;

    if is_jam_cleared || self.find_reload_type(hand, config, context).is_some() {
      hand.is_pending = true;
      self.switch_state(hand, WeaponState::Reload, context);
    } else if hand.state != WeaponState::Idle {
      self.switch_state(hand, WeaponState::Idle, context);
    }
  }

  /// Handles the reload mark (`OnMotionMark`): clears the jam for a jam's motion, else fills the magazine once.
  pub(crate) fn on_reload_mark(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    if hand.is_clearing_jam {
      self.clear_misfire(hand);
      hand.is_clearing_jam = false;
      hand.needs_reload = false;

      return;
    }

    if hand.needs_reload
      && let Some(config) = self.find_config(hand, context)
    {
      self.reload_magazine(hand, config, context);
    }
  }

  /// Clears a jam and fills the magazine (`ReloadMagazine`). The motion of a jam only clears it.
  ///
  /// Rounds of another type than the one loaded go back to the boxes. Boxes of the type are used until the magazine is
  /// full, and an emptied box is removed.
  ///
  /// An unlimited holder needs no box of a round that allows it. All its loaded rounds go back to the boxes it carries,
  /// and the magazine fills.
  pub(crate) fn reload_magazine(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    hand.needs_reload = false;

    if self.clear_misfire(hand) && hand.is_clearing_jam {
      hand.is_clearing_jam = false;

      return;
    }

    let found: Option<u8> = self.find_reload_type(hand, config, context);

    hand.next_ammo_type = None;

    let Some(ammo_type) = found else {
      return;
    };
    let is_unlimited: bool = self.is_unlimited(context, config, ammo_type);
    let loaded: ObjectWeapon = Self::get_row(context, hand);
    let mut rounds: u16 = loaded.rounds;

    if is_unlimited || ammo_type != loaded.ammo_type {
      self.unload_row(context, config, loaded);
      rounds = 0;
    }

    if is_unlimited {
      rounds = config.magazine_size;
    }

    while rounds < config.magazine_size
      && let Some(taken) = Self::take_rounds(context, config, ammo_type, config.magazine_size - rounds)
    {
      rounds += taken;
    }

    context
      .objects
      .set_magazine(hand.get_magazine(), ObjectWeapon { rounds, ammo_type });
  }

  /// Clears a jam and loads one round, and returns whether it went in (`CWeaponShotgun::AddCartridge(1)`). An unlimited
  /// holder needs no box.
  ///
  /// The tube holds one ammo type. Another type unloads the first, where X-Ray would stack both.
  pub(crate) fn add_cartridge(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) -> bool {
    self.clear_misfire(hand);

    let loaded: ObjectWeapon = Self::get_row(context, hand);
    let Some(ammo_type) = self
      .find_reload_type(hand, config, context)
      .filter(|_| loaded.rounds < config.magazine_size)
    else {
      return false;
    };
    let is_unlimited: bool = self.is_unlimited(context, config, ammo_type);
    let mut rounds: u16 = loaded.rounds;

    hand.next_ammo_type = None;

    if ammo_type != loaded.ammo_type {
      self.unload_row(context, config, loaded);
      rounds = 0;
    }

    if !is_unlimited && Self::take_rounds(context, config, ammo_type, 1).is_none() {
      return false;
    }

    rounds += 1;
    context
      .objects
      .set_magazine(hand.get_magazine(), ObjectWeapon { rounds, ammo_type });

    true
  }

  /// Returns the ammo type that a reload loads now, or `None` when the holder has none for it.
  ///
  /// It is the requested type, else the loaded one, whichever the holder carries a box of, or needs none of when it is
  /// unlimited. An empty magazine also takes the first other type carried (`HaveCartridgeInInventory`).
  pub(crate) fn find_reload_type(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    context: &HolderContext<'_>,
  ) -> Option<u8> {
    let loaded: ObjectWeapon = Self::get_row(context, hand);

    let is_boxed = |ammo_type: &u8| Self::find_box(context, config, *ammo_type).is_some();
    let others: u8 = if loaded.rounds == 0 {
      u8::try_from(config.ammo_classes.len()).unwrap_or(u8::MAX)
    } else {
      0
    };

    hand
      .next_ammo_type
      .into_iter()
      .chain([loaded.ammo_type])
      .find(|ammo_type| self.is_unlimited(context, config, *ammo_type) || is_boxed(ammo_type))
      .or_else(|| (0..others).find(is_boxed))
  }

  /// Returns whether a reload puts in one round alone, for a hud that shows it: one is missing, or the holder has no
  /// second one. A loaded weapon that takes another type is loaded anew.
  pub(crate) fn is_single_reload(&self, hand: &WeaponHand, config: &WeaponConfig, context: &HolderContext<'_>) -> bool {
    if !self.has_motion(hand, config, WeaponAction::ReloadOne, context.objects) {
      return false;
    }

    let loaded: ObjectWeapon = Self::get_row(context, hand);
    let Some(ammo_type) = self.find_reload_type(hand, config, context) else {
      return true;
    };

    if loaded.rounds > 0 && ammo_type != loaded.ammo_type {
      return false;
    }

    loaded.rounds + 1 == config.magazine_size
      || (!self.is_unlimited(context, config, ammo_type) && Self::count_rounds(context, config, ammo_type) < 2)
  }
}
