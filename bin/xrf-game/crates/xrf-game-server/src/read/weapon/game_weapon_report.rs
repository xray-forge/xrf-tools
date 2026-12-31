use std::ops::RangeInclusive;

use xrf_game_objects::EntityName;
use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::{
  ActiveSight, WeaponAttack, WeaponHandThrow, WeaponLaunch, WeaponMotionPlay, WeaponSight, WeaponStrike, WeaponThrow,
};

use crate::read::weapon::game_weapon_attribute_reading::GameWeaponAttributeReading;

/// Drawn weapon of the player, as `weapon` shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWeaponReport {
  pub(crate) hand: GameHandFrame,
  pub(crate) weapon: GameWeaponModel,
  /// Vertical and horizontal recoil of the view in radians, zero when none plays.
  pub(crate) recoil: (f32, f32),
  /// Entity that its loaded round launches, with the launch; `None` for one that fires bullets.
  pub(crate) launch: Option<(EntityName, WeaponLaunch)>,
  /// Throw of the weapon itself; `None` for one that stays in the hand.
  pub(crate) throw: Option<WeaponThrow>,
  /// Strike that the trigger makes; `None` for one that fires or is thrown.
  pub(crate) strike: Option<WeaponStrike>,
  /// Strike that its second attack makes, if it is one.
  pub(crate) second_strike: Option<WeaponStrike>,
  /// Whether its shots are suppressed.
  pub(crate) is_suppressed: bool,
  /// Entity of the scope that its sight belongs to; `None` for its own.
  pub(crate) sight_entity: Option<EntityName>,
  /// Attributes of the weapon as they are now, those that its attack has.
  pub(crate) attributes: Vec<GameWeaponAttributeReading>,
}

impl GameWeaponReport {
  /// Formats a fire mode by its queue, as X-Ray's HUD does: `A` for automatic (a negative queue), else the shots per
  /// pull.
  pub fn format_fire_mode(queue: i8) -> String {
    if queue < 0 {
      String::from("A")
    } else {
      queue.to_string()
    }
  }

  /// Describes the weapon: its state, motion, rounds, ammo, any launch, throw or strike, dispersion, attributes and any
  /// recoil.
  pub(crate) fn describe(&self) -> Vec<String> {
    let GameHandFrame {
      hand,
      config,
      appearance,
      now,
      dispersion,
      sight,
      throw_charge: _,
    } = &self.hand;
    let weapon: &GameWeaponModel = &self.weapon;
    let motion: String = hand.motion.as_ref().map_or_else(
      || String::from("no motion"),
      |motion: &WeaponMotionPlay| {
        let name: String = match motion.rounds {
          Some(rounds) => format!("{} at {rounds} rounds", motion.action.get_name()),
          None => String::from(motion.action.get_name()),
        };

        match motion.end {
          Some(end) => format!(
            "motion {name}, {} of {} ms",
            now.saturating_sub(motion.started) / 1_000,
            end.saturating_sub(motion.started) / 1_000
          ),
          None => format!("motion {name}, looping"),
        }
      },
    );

    let mut lines: Vec<String> = [
      format!(
        "{} (item {}{}) {}{}{}",
        hand.entity,
        hand.item.get_raw(),
        match (hand.attack, &config.attachment) {
          (WeaponAttack::Primary, _) => String::new(),
          (WeaponAttack::BuiltIn, _) | (_, None) => String::from(", second attack"),
          (WeaponAttack::Fitted(item), Some(attachment)) =>
            format!(", second attack of {attachment}, item {}", item.get_raw()),
        },
        hand.state.get_name(),
        if hand.is_aiming { ", aimed" } else { "" },
        if self.is_suppressed { ", suppressed" } else { "" }
      ),
      motion,
    ]
    .into();

    if let Some(throw) = &self.throw {
      lines.push(format!("carried {}", weapon.carried));
      lines.push(Self::describe_throw(throw, hand.throw));
    } else if let Some(strike) = &self.strike {
      lines.push(Self::describe_strike("strikes", strike));
    } else {
      lines.push(format!(
        "rounds {}/{}, carried {}{}",
        weapon.rounds,
        weapon.magazine_size,
        weapon.carried,
        weapon.fire_mode.map_or_else(String::new, |mode| format!(
          ", fire mode {}",
          Self::format_fire_mode(mode)
        ))
      ));
      lines.push(format!(
        "ammo {}",
        weapon.ammo.as_ref().map_or("none", EntityName::as_str)
      ));
    }

    lines.extend(
      self
        .second_strike
        .as_ref()
        .map(|strike| Self::describe_strike("second attack strikes", strike)),
    );
    lines.extend(self.launch.as_ref().map(|(projectile, launch)| {
      format!(
        "launches {projectile} at {} m/s{}",
        launch.speed,
        if launch.is_drop_compensated {
          ", raised for its drop while aimed"
        } else {
          ""
        }
      )
    }));
    lines.push(format!("dispersion {:.2} degrees", dispersion.to_degrees()));
    lines.extend(sight.as_ref().map(|sight| self.describe_sight(sight)));
    lines.extend(self.attributes.iter().map(GameWeaponAttributeReading::describe));

    if let Some(appearance) = appearance {
      lines.push(format!(
        "hidden nodes {}, attached models {}",
        if appearance.hidden_nodes.is_empty() {
          String::from("none")
        } else {
          appearance.hidden_nodes.join(", ")
        },
        appearance.attachments.len()
      ));
    }

    if self.recoil != (0.0, 0.0) {
      lines.push(format!(
        "recoil {:.2} degrees up, {:.2} aside",
        self.recoil.0.to_degrees(),
        self.recoil.1.to_degrees()
      ));
    }

    lines
  }

  /// Describes how the weapon is thrown, and its throw `now` when it is in one.
  fn describe_throw(throw: &WeaponThrow, now: Option<WeaponHandThrow>) -> String {
    let WeaponThrow {
      speed,
      charge,
      is_unlimited,
    } = throw;

    match now {
      Some(now) if now.has_left => format!("thrown at {:.1} m/s", now.speed),
      Some(now) => format!(
        "readied to leave at {:.1} m/s{}",
        now.speed,
        if now.is_held { ", held back" } else { "" }
      ),
      None => format!(
        "throws at {speed} m/s{}{}",
        charge.map_or_else(String::new, |charge| format!(
          ", held back at {} to {} m/s in {} s",
          charge.start_speed, charge.full_speed, charge.time
        )),
        if *is_unlimited { ", without end" } else { "" }
      ),
    }
  }

  /// Describes `strike`, by the definition, after `verb`.
  fn describe_strike(verb: &str, strike: &WeaponStrike) -> String {
    let WeaponStrike {
      hit,
      reach,
      max_targets,
      next_target_share,
    } = strike;
    let (yaw, pitch): (RangeInclusive<f32>, RangeInclusive<f32>) = (reach.get_yaw(), reach.get_pitch());

    format!(
      "{verb} for {} {} up to {:.2} m away, {:.0} to {:.0} degrees aside and {:.0} to {:.0} up, {max_targets} at most{}",
      hit.power,
      hit.damage_type.get_name(),
      reach.distance,
      yaw.start().to_degrees(),
      yaw.end().to_degrees(),
      pitch.start().to_degrees(),
      pitch.end().to_degrees(),
      if *max_targets > 1 {
        format!(", each ×{next_target_share} of the last")
      } else {
        String::new()
      }
    )
  }

  /// Describes `sight`: its magnification with the zoom's range, and whose it is.
  fn describe_sight(&self, sight: &ActiveSight) -> String {
    let ActiveSight {
      sight: WeaponSight {
        magnification: greatest,
        zoom,
      },
      item,
      magnification,
      ..
    } = sight;

    format!(
      "sight x{magnification:.2}{}{}",
      zoom.map_or_else(String::new, |zoom| format!(
        " of x{:.2} to x{greatest:.2} in {} steps",
        zoom.least_magnification, zoom.steps
      )),
      match (item, &self.sight_entity) {
        (Some(item), Some(entity)) => format!(", {entity} (item {})", item.get_raw()),
        _ => String::from(", its own"),
      }
    )
  }
}
