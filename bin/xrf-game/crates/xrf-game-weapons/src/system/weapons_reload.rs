use xrf_game_objects::ObjectWeapon;

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// `Reload`: lowered from the sights, then a shell-by-shell shotgun opens if it has room and a cartridge to load, and
  /// anything else reloads if it can (`TryReload`).
  pub(crate) fn reload(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    if config.is_tri_state_reload {
      let rounds: u16 = Self::get_rounds(context.objects, hand.item);

      if rounds >= config.magazine_size || !self.has_cartridges(hand, (config, context), 1) {
        return;
      }

      self.zoom_out(hand, (config, context));
      hand.reload_stage = WeaponReloadStage::Open;
      self.switch_state(hand, WeaponState::Reload, context);

      return;
    }

    self.zoom_out(hand, (config, context));
    self.try_reload(hand, (config, context));
  }

  /// `kWPN_NEXT`, `SwitchAmmoType`: the next ammo type after the loaded one that a box is carried of goes in at a
  /// reload started now.
  pub(crate) fn switch_ammo_type(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut HolderContext<'_>),
  ) {
    let count: usize = config.ammo_classes.len();
    let loaded: usize = usize::from(Self::get_ammo_type(context.objects, hand.item));
    let Some(next) = (1..count)
      .map(|offset| (loaded + offset) % count)
      .filter_map(|index| u8::try_from(index).ok())
      .find(|index| Self::find_box(context, (config, *index)).is_some())
    else {
      return;
    };

    hand.next_ammo_type = Some(next);
    self.reload(hand, (config, context));
  }

  /// `TryReload`: reloads to clear a jam over loaded rounds, with a box of the type the reload loads or from nothing
  /// for an unlimited holder, or, on an empty magazine, with the first type a box is carried of; else the weapon idles.
  fn try_reload(&mut self, hand: &mut WeaponHand, (config, context): (&WeaponConfig, &mut HolderContext<'_>)) {
    let row: ObjectWeapon = Self::get_row(context, hand.item);
    let ammo_type: u8 = hand.next_ammo_type.unwrap_or(row.ammo_type);
    let is_misfired: bool = self.is_misfired(hand.item);
    let can_load: bool =
      Self::find_box(context, (config, ammo_type)).is_some() || self.is_unlimited(context, (config, hand.item));

    if (is_misfired && row.rounds > 0) || can_load {
      hand.is_pending = true;
      self.switch_state(hand, WeaponState::Reload, context);

      return;
    }

    if row.rounds == 0 {
      for ammo_type in 0..config.ammo_classes.len() {
        let ammo_type: u8 = u8::try_from(ammo_type).unwrap_or(u8::MAX);

        if Self::find_box(context, (config, ammo_type)).is_some() {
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

  /// `OnMotionMark` in a reload: clears only the jam where the motion is the jam's, else fills the magazine still owed.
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
      self.reload_magazine(hand, (config, context));
    }
  }

  /// `ReloadMagazine`: clears a jam (only that, for the jam's motion), takes the type asked for, else on an empty
  /// magazine the first type carried, unloads rounds of another type into the boxes, then fills from boxes of the type
  /// until full or none is left, an emptied box thrown away. An unlimited holder seeks no box: the rounds loaded go
  /// back to the boxes it carries, and the magazine fills full of the type asked for, taking nothing.
  pub(crate) fn reload_magazine(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut HolderContext<'_>),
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

    if self.is_unlimited(context, (config, hand.item)) {
      if row.rounds > 0
        && let Some(section) = config.ammo_classes.get(usize::from(loaded))
      {
        self.unload(context, (section, row.rounds), true);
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

    if Self::find_box(context, (config, ammo_type)).is_none() && row.rounds == 0 {
      match (0..config.ammo_classes.len())
        .filter_map(|index| u8::try_from(index).ok())
        .find(|index| Self::find_box(context, (config, *index)).is_some())
      {
        Some(found) => ammo_type = found,
        None => return,
      }
    }

    if Self::find_box(context, (config, ammo_type)).is_none() {
      return;
    }

    if row.rounds > 0 && ammo_type != loaded {
      if let Some(section) = config.ammo_classes.get(usize::from(loaded)) {
        self.unload(context, (section, row.rounds), false);
      }

      row.rounds = 0;
    }

    row.ammo_type = ammo_type;

    while row.rounds < config.magazine_size {
      let Some(taken) = Self::take_rounds(context, (config, ammo_type), config.magazine_size - row.rounds) else {
        break;
      };

      row.rounds += taken;
    }

    context.objects.set_weapon(hand.item, row);
  }

  /// `CWeaponShotgun::AddCartridge(1)`: clears a jam, takes the type asked for, then loads one round of the type
  /// carried, or from nothing for an unlimited holder. Answers whether one went in. The tube here holds one type, so a
  /// type asked for unloads the other first where X-Ray would stack both.
  pub(crate) fn add_cartridge(
    &mut self,
    hand: &mut WeaponHand,
    (config, context): (&WeaponConfig, &mut HolderContext<'_>),
  ) -> bool {
    if let Some(mut item) = self.items.get_mut(hand.item, self.tick) {
      item.is_misfired = false;
    }

    if let Some(next) = hand.next_ammo_type.take() {
      let is_unlimited: bool = self.is_unlimited(context, (config, hand.item));
      let mut row: ObjectWeapon = Self::get_row(context, hand.item);

      if row.rounds > 0
        && next != row.ammo_type
        && let Some(section) = config.ammo_classes.get(usize::from(row.ammo_type))
      {
        self.unload(context, (section, row.rounds), is_unlimited);
        row.rounds = 0;
      }

      row.ammo_type = next;
      context.objects.set_weapon(hand.item, row);
    }

    if !self.has_cartridges(hand, (config, context), 1) {
      return false;
    }

    let mut row: ObjectWeapon = Self::get_row(context, hand.item);

    if row.rounds >= config.magazine_size {
      return false;
    }

    let taken: u16 = if self.is_unlimited(context, (config, hand.item)) {
      1
    } else {
      let Some(taken) = Self::take_rounds(context, (config, row.ammo_type), 1) else {
        return false;
      };

      taken
    };

    row.rounds += taken;
    context.objects.set_weapon(hand.item, row);

    true
  }

  /// `HaveCartridgeInInventory`: always for an unlimited holder, else whether `count` rounds of the loaded type are
  /// carried. An empty weapon also counts the other types in order and takes the one that makes the count, as X-Ray
  /// does; a loaded one keeps its type, as the magazine here holds one type.
  pub(crate) fn has_cartridges(
    &self,
    hand: &WeaponHand,
    (config, context): (&WeaponConfig, &mut HolderContext<'_>),
    count: u32,
  ) -> bool {
    if self.is_unlimited(context, (config, hand.item)) {
      return true;
    }

    let mut row: ObjectWeapon = Self::get_row(context, hand.item);
    let mut carried: u32 = Self::count_rounds(context, (config, row.ammo_type));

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

      carried += Self::count_rounds(context, (config, ammo_type));

      if carried >= count {
        row.ammo_type = ammo_type;
        context.objects.set_weapon(hand.item, row);

        return true;
      }
    }

    false
  }
}
