use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_config_key::WeaponConfigKey;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_hand_strike::WeaponHandStrike;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl<'a> Weapons<'a> {
  /// Returns the second attack of the firearm of `entity` with the `fitted` items in it: that of the first attachment
  /// to have one, else the one built in.
  pub fn find_secondary(
    configs: &WeaponConfigs,
    entity: &EntityName,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> Option<WeaponAttack> {
    Self::list_attachments(configs, objects, fitted)
      .find(|(_, attachment)| attachment.secondary.is_some())
      .map(|(item, _)| WeaponAttack::Fitted(item))
      .or_else(|| configs.has_built_in_secondary(entity).then_some(WeaponAttack::BuiltIn))
  }

  /// Names the values of the attack that the weapon in `hand` is in, with the `fitted` items in it.
  pub fn get_config_key(
    configs: &WeaponConfigs,
    hand: &WeaponHand,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> WeaponConfigKey {
    Self::get_attack_key(configs, &hand.entity, hand.attack, objects, fitted)
  }

  /// Names the values of `attack` of a weapon of `entity`, with the `fitted` items in it.
  pub fn get_attack_key(
    configs: &WeaponConfigs,
    entity: &EntityName,
    attack: WeaponAttack,
    objects: &ObjectRegistry,
    fitted: &[ObjectId],
  ) -> WeaponConfigKey {
    let secondary: Option<WeaponAttack> = if attack.is_second() {
      Some(attack)
    } else {
      Self::find_secondary(configs, entity, objects, fitted)
    };

    WeaponConfigKey {
      weapon: entity.clone(),
      attachment: match secondary {
        Some(WeaponAttack::Fitted(item)) => objects.get_entity(item).cloned(),
        _ => None,
      },
      is_secondary: attack.is_second(),
    }
  }

  /// Names the values of `attack` of the weapon in `hand`, with what is fitted in it now.
  pub(crate) fn get_hand_key(
    &self,
    hand: &WeaponHand,
    attack: WeaponAttack,
    context: &HolderContext<'_>,
  ) -> WeaponConfigKey {
    Self::get_attack_key(
      self.get_configs(),
      &hand.entity,
      attack,
      context.objects,
      &context.inventory.list_fitted(context.objects, hand.item),
    )
  }

  /// Returns the values of the attack that the weapon in `hand` is in, or `None` for no weapon.
  pub(crate) fn find_config(&self, hand: &WeaponHand, context: &HolderContext<'_>) -> Option<&'a WeaponConfig> {
    self.find_attack(hand, hand.attack, context)
  }

  /// Returns the values of `attack` of the weapon in `hand`, whichever attack it is in, or `None` for no weapon.
  pub(crate) fn find_attack(
    &self,
    hand: &WeaponHand,
    attack: WeaponAttack,
    context: &HolderContext<'_>,
  ) -> Option<&'a WeaponConfig> {
    self.share_configs().find(&self.get_hand_key(hand, attack, context))
  }

  /// Takes up the attack that the weapon of a new `hand` was last in, or its own where the other is off by now or is
  /// one that no weapon switches to.
  pub(crate) fn restore_attack(&mut self, hand: &mut WeaponHand, context: &HolderContext<'_>) {
    if self.items.get(hand.item).is_some_and(|item| item.is_secondary) {
      let attack: WeaponAttack = self
        .find_second_attack(hand, context)
        .filter(|(_, config)| config.strike.is_none())
        .map_or(WeaponAttack::Primary, |(attack, _)| attack);

      self.set_attack(hand, attack);
    }
  }

  /// Puts the weapon in `hand` back to its own attack once the attachment with the other is off, or the weapon has
  /// changed hands, whatever they were doing with it. One idling by a hud that it no longer has starts to idle anew. A
  /// strike with an attachment that is off by now does not land.
  pub(crate) fn sync_attack(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    if let Some(WeaponHandStrike {
      attack: WeaponAttack::Fitted(attachment),
      ..
    }) = hand.strike
      && !Self::is_fitted(attachment, hand, context)
    {
      self.take_back_strike(hand, context);
    }

    let is_last: bool = self.items.get(hand.item).is_some_and(|item| item.is_secondary);
    let is_kept: bool = match hand.attack {
      WeaponAttack::Primary => true,
      WeaponAttack::BuiltIn => is_last && self.get_configs().has_built_in_secondary(&hand.entity),
      WeaponAttack::Fitted(attachment) => is_last && Self::is_fitted(attachment, hand, context),
    };

    if is_kept {
      self.renew_idle(hand, context);

      return;
    }

    self.set_attack(hand, WeaponAttack::Primary);
    hand.is_working = false;
    hand.needs_reload = false;
    hand.reload_stage = WeaponReloadStage::Open;
    hand.was_empty = false;

    if hand.state != WeaponState::Hiding
      && let Some(config) = self.find_config(hand, context)
    {
      self.lower_sights(hand, config, context);
      self.switch_state(hand, WeaponState::Idle, context);
    }
  }

  /// Returns whether `attachment` is fitted in the weapon in `hand`, or in something that is.
  fn is_fitted(attachment: ObjectId, hand: &WeaponHand, context: &HolderContext<'_>) -> bool {
    context
      .inventory
      .list_fitted(context.objects, hand.item)
      .contains(&attachment)
  }

  /// Plays the idle motion of an idle weapon again where its hud, which changes with what is fitted, has not the one it
  /// plays.
  fn renew_idle(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    let (WeaponState::Idle, Some(play)) = (hand.state, &hand.motion) else {
      return;
    };
    let action: WeaponAction = play.action;
    let Some(config) = self.find_config(hand, context) else {
      return;
    };
    let is_playing: bool = self
      .get_configs()
      .find_hud(config)
      .is_none_or(|hud| hud.motions.has_play(play));

    if !is_playing && self.has_motion(hand, config, action, context.objects) {
      self.play_idle(hand, config, context);
    }
  }

  /// Switches an idle weapon from its own attack to its second one, or back, at the end of the switch motion or at once
  /// without one that ends (`CWeaponMagazinedWGrenade::SwitchMode`). A second attack that is a strike is made at once
  /// instead.
  pub(crate) fn switch_attack(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    if hand.state != WeaponState::Idle {
      return;
    }

    if let Some(strike) = self.find_second_strike(hand, context) {
      self.start_strike(hand, strike, config, context);

      return;
    }

    let next: WeaponAttack = match hand.attack {
      WeaponAttack::Primary => match self.find_second_attack(hand, context) {
        Some((secondary, _)) => secondary,
        None => return,
      },
      WeaponAttack::BuiltIn | WeaponAttack::Fitted(_) => WeaponAttack::Primary,
    };

    self.lower_sights(hand, config, context);
    self.set_attack(hand, next);

    let Some(config) = self.find_config(hand, context) else {
      return;
    };

    if self.has_ending_motion(hand, config, WeaponAction::SwitchAttack, context.objects) {
      hand.is_pending = true;
      self.play_action(
        hand,
        WeaponAction::SwitchAttack,
        WeaponState::SwitchAttack,
        config,
        context,
      );
    } else {
      self.play_idle(hand, config, context);
    }

    self.emit(hand, WeaponEventKind::SwitchAttack, context);
  }

  /// Returns the second attack of the weapon in `hand`, as [`Self::find_secondary`] does, with its values.
  pub(crate) fn find_second_attack(
    &self,
    hand: &WeaponHand,
    context: &HolderContext<'_>,
  ) -> Option<(WeaponAttack, &'a WeaponConfig)> {
    let attack: WeaponAttack = Self::find_secondary(
      self.get_configs(),
      &hand.entity,
      context.objects,
      &context.inventory.list_fitted(context.objects, hand.item),
    )?;

    Some((attack, self.find_attack(hand, attack, context)?))
  }

  /// Sets the attack of the weapon in `hand`, which it is drawn with the next time too.
  fn set_attack(&mut self, hand: &mut WeaponHand, attack: WeaponAttack) {
    hand.attack = attack;
    hand.next_ammo_type = None;
    hand.is_clearing_jam = false;

    // The row is that of the weapon's own attack, whichever is taken up.
    if let Some(config) = self.share_configs().get(&hand.entity) {
      self.get_item_or_new(hand.item, config).is_secondary = attack != WeaponAttack::Primary;
    }
  }
}
