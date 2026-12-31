use xrf_game_contract::{Strike, StrikeHit, WeaponCommand};

use crate::attribute::weapon_attribute::WeaponAttribute;
use crate::config::weapon_config::WeaponConfig;
use crate::definition::weapon_strike::WeaponStrike;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_hand_strike::WeaponHandStrike;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Applies `command` to a weapon that strikes. The trigger strikes once for each press. The aim control and the
  /// switch of attacks both make its second attack where that is a strike too.
  pub(crate) fn act_on_strike(
    &mut self,
    hand: &mut WeaponHand,
    command: WeaponCommand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    match command {
      WeaponCommand::Fire { is_down: true } => {
        self.start_strike(
          hand,
          WeaponHandStrike {
            attack: hand.attack,
            has_landed: false,
          },
          config,
          context,
        );
      }
      WeaponCommand::Aim { is_down: true } => {
        if let Some(strike) = self.find_second_strike(hand, context) {
          self.start_strike(hand, strike, config, context);
        }
      }
      WeaponCommand::SwitchAttack if !hand.is_pending => self.switch_attack(hand, config, context),
      WeaponCommand::ReleaseAll => self.take_back_strike(hand, context),
      WeaponCommand::Fire { is_down: false }
      | WeaponCommand::Aim { is_down: false }
      | WeaponCommand::Reload
      | WeaponCommand::FireMode { .. }
      | WeaponCommand::NextAmmoType
      | WeaponCommand::Zoom { .. }
      | WeaponCommand::SwitchAttack => {}
    }
  }

  /// Returns the strike that the weapon in `hand`, in its own attack, makes as its second one; `None` where it has none
  /// or the second attack is no strike.
  pub(crate) fn find_second_strike(&self, hand: &WeaponHand, context: &HolderContext<'_>) -> Option<WeaponHandStrike> {
    let (attack, config) = self.find_second_attack(hand, context)?;

    (!hand.attack.is_second() && config.strike.is_some()).then_some(WeaponHandStrike {
      attack,
      has_landed: false,
    })
  }

  /// Starts `strike` with an idle weapon, whose current attack is `config`. It is lowered from the sights first.
  pub(crate) fn start_strike(
    &mut self,
    hand: &mut WeaponHand,
    strike: WeaponHandStrike,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    if hand.state != WeaponState::Idle || hand.is_pending {
      return;
    }

    self.lower_sights(hand, config, context);
    hand.is_working = false;
    hand.strike = Some(strike);
    self.switch_state(hand, WeaponState::Strike, context);
  }

  /// Ends a strike that has not landed yet, so that it hits nobody.
  pub(crate) fn take_back_strike(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    if hand.strike.is_some_and(|strike| !strike.has_landed) {
      hand.strike = None;
      hand.motion = None;
      self.switch_state(hand, WeaponState::Idle, context);
    }
  }

  /// Plays the motion of the stage of a strike that `hand` is in. No other action starts until the weapon idles again.
  pub(crate) fn enter_strike(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let state: WeaponState = hand.state;
    let action: WeaponAction = Self::get_strike_action(hand, state);

    hand.is_pending = true;
    self.play_action(hand, action, state, config, context);
  }

  /// Moves a strike on at the end of its first motion, where it lands if no mark had it land before. The motion that
  /// draws the weapon back follows where the hud has one.
  pub(crate) fn on_strike_end(
    &mut self,
    hand: &mut WeaponHand,
    config: &WeaponConfig,
    context: &mut HolderContext<'_>,
  ) {
    self.land_strike(hand, context);

    let action: WeaponAction = Self::get_strike_action(hand, WeaponState::StrikeEnd);

    if self.has_motion(hand, config, action, context.objects) {
      self.switch_state(hand, WeaponState::StrikeEnd, context);
    } else {
      self.end_strike(hand, context);
    }
  }

  /// Idles the weapon after a strike.
  pub(crate) fn end_strike(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    hand.strike = None;
    self.switch_state(hand, WeaponState::Idle, context);
  }

  /// Lands the strike of `hand` from the holder's eye along its aim, unless it has landed already
  /// (`CWeaponKnife::OnKnifeStrike`).
  ///
  /// Its power and impulse are those of the attack as its modifiers leave them, the power also multiplied by what the
  /// holder deals.
  pub(crate) fn land_strike(&self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    let Some(landing) = hand.strike.as_mut().filter(|strike| !strike.has_landed) else {
      return;
    };

    landing.has_landed = true;

    let WeaponHandStrike { attack, .. } = *landing;
    let Some((config, strike)) = self
      .find_attack(hand, attack, context)
      .and_then(|config| Some((config, config.strike.as_ref()?)))
    else {
      return;
    };
    let WeaponStrike {
      hit,
      reach,
      max_targets,
      next_target_share,
    } = strike;
    let [power, impulse]: [f32; 2] = context.get_attack_modifiers(hand, attack).get_current(
      [WeaponAttribute::HitPower, WeaponAttribute::Impulse],
      config,
      false,
    );

    self.emit_of(hand, attack, WeaponEventKind::Strike, context);
    context.strikes.push(Strike {
      striker: context.holder,
      weapon: attack.get_source(hand.item),
      aim: context.shooter.aim,
      reach: reach.clone(),
      hit: StrikeHit {
        power: power * self.damage_dealt,
        impulse,
        ..hit.clone()
      },
      max_targets: *max_targets,
      next_target_share: *next_target_share,
    });
  }

  /// Returns the action of the strike of `hand` at the stage `state`: that of a second strike where the attack is not
  /// the one that the trigger fires.
  fn get_strike_action(hand: &WeaponHand, state: WeaponState) -> WeaponAction {
    let is_second: bool = hand.strike.is_some_and(|strike| strike.attack != hand.attack);

    match (is_second, state) {
      (false, WeaponState::StrikeEnd) => WeaponAction::StrikeEnd,
      (false, _) => WeaponAction::Strike,
      (true, WeaponState::StrikeEnd) => WeaponAction::SecondaryStrikeEnd,
      (true, _) => WeaponAction::SecondaryStrike,
    }
  }
}
