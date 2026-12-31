use xrf_game_objects::EntityName;
use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::{ActiveSight, WeaponAttack, WeaponLaunch, WeaponMotionPlay, WeaponSight};

use crate::read::weapon::game_weapon_attribute_reading::GameWeaponAttributeReading;

/// Drawn firearm of the player, as `weapon` shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWeaponReport {
  pub(crate) hand: GameHandFrame,
  pub(crate) weapon: GameWeaponModel,
  /// Vertical and horizontal recoil of the view in radians, zero when none plays.
  pub(crate) recoil: (f32, f32),
  /// Entity that its loaded round launches, with the launch; `None` for one that fires bullets.
  pub(crate) launch: Option<(EntityName, WeaponLaunch)>,
  /// Whether its shots are suppressed.
  pub(crate) is_suppressed: bool,
  /// Entity of the scope that its sight belongs to; `None` for its own.
  pub(crate) sight_entity: Option<EntityName>,
  /// Its attributes as they are now.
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

  /// Describes the firearm: its state, motion, rounds, ammo, any launch, dispersion, attributes and any recoil.
  pub(crate) fn describe(&self) -> Vec<String> {
    let GameHandFrame {
      hand,
      config,
      appearance,
      now,
      dispersion,
      sight,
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
      format!(
        "rounds {}/{}, carried {}{}",
        weapon.rounds,
        weapon.magazine_size,
        weapon.carried,
        weapon.fire_mode.map_or_else(String::new, |mode| format!(
          ", fire mode {}",
          Self::format_fire_mode(mode)
        ))
      ),
      format!("ammo {}", weapon.ammo.as_ref().map_or("none", EntityName::as_str)),
    ]
    .into();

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
