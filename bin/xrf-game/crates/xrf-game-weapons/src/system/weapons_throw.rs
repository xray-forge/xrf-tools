use xrf_game_contract::{ProjectileLaunch, WeaponCommand};

use crate::config::weapon_config::WeaponConfig;
use crate::definition::weapon_throw::WeaponThrow;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_hand::WeaponHand;
use crate::state::weapon_hand_throw::WeaponHandThrow;
use crate::state::weapon_state::WeaponState;
use crate::system::holder_context::HolderContext;
use crate::system::weapons::Weapons;

impl Weapons<'_> {
  /// Applies `command` to a weapon that is thrown as `throw` says (`CMissile::Action`).
  ///
  /// The trigger readies the weapon and throws it at once. The aim control readies it, holds it back while it is down
  /// and throws it on release. [`WeaponCommand::ReleaseAll`] takes back a throw that has not begun its last motion.
  pub(crate) fn act_on_throw(
    &mut self,
    hand: &mut WeaponHand,
    command: WeaponCommand,
    throw: &WeaponThrow,
    context: &mut HolderContext<'_>,
  ) {
    match command {
      WeaponCommand::Fire { is_down: true } => self.start_throw(hand, throw.speed, false, context),
      WeaponCommand::Aim { is_down: true } => {
        if let Some(charge) = &throw.charge {
          self.start_throw(hand, charge.start_speed, true, context);
        }
      }
      WeaponCommand::Aim { is_down: false } => {
        if let Some(throw) = &mut hand.throw {
          throw.is_held = false;
        }

        if hand.state == WeaponState::ThrowHold {
          self.switch_state(hand, WeaponState::Throw, context);
        }
      }
      WeaponCommand::ReleaseAll if matches!(hand.state, WeaponState::ThrowStart | WeaponState::ThrowHold) => {
        Self::take_back_throw(hand);
        self.switch_state(hand, WeaponState::Idle, context);
      }
      WeaponCommand::Fire { is_down: false }
      | WeaponCommand::ReleaseAll
      | WeaponCommand::Reload
      | WeaponCommand::FireMode { .. }
      | WeaponCommand::NextAmmoType
      | WeaponCommand::Zoom { .. }
      | WeaponCommand::SwitchAttack => {}
    }
  }

  /// Readies an idle weapon for a throw at `speed`, held back where `is_held`.
  fn start_throw(&mut self, hand: &mut WeaponHand, speed: f32, is_held: bool, context: &mut HolderContext<'_>) {
    if hand.state != WeaponState::Idle {
      return;
    }

    hand.throw = Some(WeaponHandThrow {
      speed,
      is_held,
      has_left: false,
    });
    self.switch_state(hand, WeaponState::ThrowStart, context);
  }

  /// Ends the throw that `hand` is in, with its motion, so that none of its stages follows.
  pub(crate) fn take_back_throw(hand: &mut WeaponHand) {
    if hand.throw.take().is_some() {
      hand.motion = None;
    }
  }

  /// Enters the stage of a throw that `hand` is in. No other action starts until the weapon idles again.
  pub(crate) fn enter_throw(&mut self, hand: &mut WeaponHand, config: &WeaponConfig, context: &mut HolderContext<'_>) {
    let action: WeaponAction = match hand.state {
      WeaponState::ThrowStart => {
        self.emit(hand, WeaponEventKind::ThrowStart, context);

        WeaponAction::ThrowStart
      }
      WeaponState::ThrowHold => WeaponAction::ThrowHold,
      _ => WeaponAction::Throw,
    };
    let state: WeaponState = hand.state;

    hand.is_pending = true;

    // A stage lasts as long as its own motion. One without a motion that ends is over at once.
    if state != WeaponState::ThrowHold {
      hand.motion = None;
    }

    self.play_action(hand, action, state, config, context);

    if state != WeaponState::ThrowHold && hand.motion.as_ref().is_some_and(|motion| motion.end.is_none()) {
      hand.motion = None;
    }
  }

  /// Moves a throw on after its first stage: a held one waits, and any other is thrown.
  pub(crate) fn on_throw_ready(&mut self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    let is_held: bool = hand.throw.is_some_and(|throw| throw.is_held);

    self.switch_state(
      hand,
      if is_held {
        WeaponState::ThrowHold
      } else {
        WeaponState::Throw
      },
      context,
    );
  }

  /// Charges a throw held back for `delta` seconds more.
  pub(crate) fn charge_throw(&self, hand: &mut WeaponHand, delta: f32, context: &HolderContext<'_>) {
    if let Some(charge) = self
      .find_config(hand, context)
      .and_then(|config| config.throw.as_ref()?.charge.as_ref())
      && let Some(throw) = &mut hand.throw
    {
      throw.speed = charge.gain(throw.speed, delta);
    }
  }

  /// Throws the weapon in `hand` from the holder's eye along its aim, unless it has left the hand already
  /// (`CMissile::Throw`). The holder no longer has it, unless its throws are unlimited.
  pub(crate) fn release_throw(&self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) {
    let Some(is_unlimited) = self
      .find_config(hand, context)
      .and_then(|config| Some(config.throw.as_ref()?.is_unlimited))
    else {
      return;
    };
    let Some(throw) = hand.throw.as_mut().filter(|throw| !throw.has_left) else {
      return;
    };

    throw.has_left = true;
    context.launches.push(ProjectileLaunch {
      shooter: context.holder,
      weapon: None,
      projectile: hand.entity.clone(),
      aim: context.shooter.aim,
      speed: throw.speed,
      is_drop_compensated: false,
    });

    if !is_unlimited {
      context.inventory.use_up(context.objects, hand.item);
    }
  }

  /// Lets a weapon that a holder readied before it died, and still has, fall from its hand, live. Returns whether it
  /// did.
  pub(crate) fn drop_readied(&self, hand: &mut WeaponHand, context: &mut HolderContext<'_>) -> bool {
    let is_held: bool = context.objects.get_parent(hand.item) == Some(context.holder);

    if context.objects.is_alive(context.holder) || !hand.is_readied() || !is_held {
      return false;
    }

    if let Some(throw) = &mut hand.throw {
      throw.speed = 0.0;
    }

    self.release_throw(hand, context);

    true
  }
}
