use xrf_game_objects::ObjectWeapon;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Starts a reload after lowering the weapon from the sights (`Reload`, `TryReload`). A shotgun that loads single
  /// cartridges opens if it has room and a cartridge to load.
  pub(crate) fn reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    if config.is_tri_state_reload {
      let rounds: u16 = Self::get_rounds(context.objects, hand.item);

      if rounds >= config.magazine_size || !self.has_cartridges(hand, config, context, 1) {
        return;
      }

      self.zoom_out(hand, config, context);
      hand.reload_stage = WeaponReloadStage::Open;
      self.switch_state(hand, WeaponState::Reload, context);

      return;
    }

    self.zoom_out(hand, config, context);
    self.try_reload(hand, config, context);
  }

  /// Starts a reload with the next ammo type that the holder carries a box of (`kWPN_NEXT`, `SwitchAmmoType`).
  pub(crate) fn switch_ammo_type(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    let count: usize = config.ammo_classes.len();
    let loaded: usize = usize::from(Self::get_ammo_type(context.objects, hand.item));
    let Some(next) = (1..count)
      .map(|offset| (loaded + offset) % count)
      .filter_map(|index| u8::try_from(index).ok())
      .find(|index| Self::find_box(context, config, *index).is_some())
    else {
      return;
    };

    hand.next_ammo_type = Some(next);
    self.reload(hand, config, context);
  }

  /// Starts a reload where one is possible, else idles the weapon (`TryReload`).
  ///
  /// A reload needs a jam over loaded rounds, a box of the type to load, or an unlimited holder. An empty magazine
  /// takes the first type the holder carries.
  fn try_reload(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let row: ObjectWeapon = Self::get_row(context, hand.item);
    let ammo_type: u8 = hand.next_ammo_type.unwrap_or(row.ammo_type);
    let is_misfired: bool = self.is_misfired(hand.item);
    let can_load: bool =
      Self::find_box(context, config, ammo_type).is_some() || self.is_unlimited(context, config, hand.item);

    if (is_misfired && row.rounds > 0) || can_load {
      hand.is_pending = true;
      self.switch_state(hand, WeaponState::Reload, context);

      return;
    }

    if row.rounds == 0 {
      for ammo_type in 0..config.ammo_classes.len() {
        let ammo_type: u8 = u8::try_from(ammo_type).unwrap_or(u8::MAX);

        if Self::find_box(context, config, ammo_type).is_some() {
          hand.next_ammo_type = Some(ammo_type);
          hand.is_pending = true;
          self.switch_state(hand, WeaponState::Reload, context);

          return;
        }
      }
    }

    if hand.state != WeaponState::Idle {
      self.switch_state(hand, WeaponState::Idle, context);
    }
  }

  /// Handles the reload mark (`OnMotionMark`): clears the jam for a jam's motion, else fills the magazine once.
  pub(crate) fn on_reload_mark(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    if hand.is_clearing_jam {
      if let Some(mut item) = self.items.get_mut(hand.item, self.tick) {
        item.is_misfired = false;
      }

      hand.is_clearing_jam = false;
      hand.needs_reload = false;

      return;
    }

    let configs: &WeaponConfigs = self.share_configs();

    if hand.needs_reload
      && let Some(config) = configs.get(&hand.section)
    {
      self.reload_magazine(hand, config, context);
    }
  }

  /// Clears a jam and fills the magazine (`ReloadMagazine`). The motion of a jam only clears it.
  ///
  /// The reload loads the requested type, or for an empty magazine the first type carried. Rounds of another type go
  /// back to the boxes. Boxes of the type are used until the magazine is full, and an emptied box is removed.
  ///
  /// An unlimited holder needs no box. Its loaded rounds go back to the boxes it carries, and the magazine fills with
  /// the requested type.
  pub(crate) fn reload_magazine(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    hand.needs_reload = false;

    if let Some(mut item) = self.items.get_mut(hand.item, self.tick)
      && item.is_misfired
    {
      item.is_misfired = false;

      if hand.is_clearing_jam {
        hand.is_clearing_jam = false;

        return;
      }
    }

    let mut row: ObjectWeapon = Self::get_row(context, hand.item);
    let loaded: u8 = row.ammo_type;
    let mut ammo_type: u8 = hand.next_ammo_type.take().unwrap_or(row.ammo_type);

    if self.is_unlimited(context, config, hand.item) {
      if row.rounds > 0
        && let Some(section) = config.ammo_classes.get(usize::from(loaded))
      {
        self.unload(context, section, row.rounds, true);
      }

      context.objects.set_weapon(
        hand.item,
        ObjectWeapon {
          rounds: config.magazine_size,
          ammo_type,
          ..row
        },
      );

      return;
    }

    if Self::find_box(context, config, ammo_type).is_none() && row.rounds == 0 {
      match (0..config.ammo_classes.len())
        .filter_map(|index| u8::try_from(index).ok())
        .find(|index| Self::find_box(context, config, *index).is_some())
      {
        Some(found) => ammo_type = found,
        None => return,
      }
    }

    if Self::find_box(context, config, ammo_type).is_none() {
      return;
    }

    if row.rounds > 0 && ammo_type != loaded {
      if let Some(section) = config.ammo_classes.get(usize::from(loaded)) {
        self.unload(context, section, row.rounds, false);
      }

      row.rounds = 0;
    }

    row.ammo_type = ammo_type;

    while row.rounds < config.magazine_size {
      let Some(taken) = Self::take_rounds(context, config, ammo_type, config.magazine_size - row.rounds) else {
        break;
      };

      row.rounds += taken;
    }

    context.objects.set_weapon(hand.item, row);
  }

  /// Clears a jam and loads one round, and returns whether it went in (`CWeaponShotgun::AddCartridge(1)`). An unlimited
  /// holder needs no box.
  ///
  /// The tube holds one ammo type. A requested type unloads the other first, where X-Ray would stack both.
  pub(crate) fn add_cartridge(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) -> bool {
    if let Some(mut item) = self.items.get_mut(hand.item, self.tick) {
      item.is_misfired = false;
    }

    if let Some(next) = hand.next_ammo_type.take() {
      let is_unlimited: bool = self.is_unlimited(context, config, hand.item);
      let mut row: ObjectWeapon = Self::get_row(context, hand.item);

      if row.rounds > 0
        && next != row.ammo_type
        && let Some(section) = config.ammo_classes.get(usize::from(row.ammo_type))
      {
        self.unload(context, section, row.rounds, is_unlimited);
        row.rounds = 0;
      }

      row.ammo_type = next;
      context.objects.set_weapon(hand.item, row);
    }

    if !self.has_cartridges(hand, config, context, 1) {
      return false;
    }

    let mut row: ObjectWeapon = Self::get_row(context, hand.item);

    if row.rounds >= config.magazine_size {
      return false;
    }

    let taken: u16 = if self.is_unlimited(context, config, hand.item) {
      1
    } else {
      let Some(taken) = Self::take_rounds(context, config, row.ammo_type, 1) else {
        return false;
      };

      taken
    };

    row.rounds += taken;
    context.objects.set_weapon(hand.item, row);

    true
  }

  /// Returns whether the holder carries `count` rounds of the loaded type (`HaveCartridgeInInventory`). It is always
  /// true for an unlimited holder.
  ///
  /// An empty weapon adds up the other types in order and switches to the one that reaches the count, as in X-Ray. A
  /// loaded one keeps its type, because the magazine holds one type.
  pub(crate) fn has_cartridges(
    &self,
    hand: &WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
    count: u32,
  ) -> bool {
    if self.is_unlimited(context, config, hand.item) {
      return true;
    }

    let mut row: ObjectWeapon = Self::get_row(context, hand.item);
    let mut carried: u32 = Self::count_rounds(context, config, row.ammo_type);

    if carried >= count || row.rounds > 0 {
      return carried >= count;
    }

    for index in 0..config.ammo_classes.len() {
      let Ok(ammo_type) = u8::try_from(index) else {
        break;
      };

      if ammo_type == row.ammo_type {
        continue;
      }

      carried += Self::count_rounds(context, config, ammo_type);

      if carried >= count {
        row.ammo_type = ammo_type;
        context.objects.set_weapon(hand.item, row);

        return true;
      }
    }

    false
  }
}
