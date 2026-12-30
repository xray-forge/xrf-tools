use xrf_game_objects::EntityName;
use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::WeaponMotionPlay;

use crate::read::weapon::game_weapon_attribute_reading::GameWeaponAttributeReading;

/// Drawn firearm of the player, as `weapon` shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWeaponReport {
  pub(crate) hand: GameHandFrame,
  pub(crate) weapon: GameWeaponModel,
  /// Vertical and horizontal recoil of the view in radians, zero when none plays.
  pub(crate) recoil: (f32, f32),
  /// Whether its shots are suppressed.
  pub(crate) is_suppressed: bool,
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

  /// Describes the firearm: its state, motion, rounds, ammo, dispersion, attributes and any recoil.
  pub(crate) fn describe(&self) -> Vec<String> {
    let GameHandFrame {
      hand,
      appearance,
      now,
      dispersion,
    } = &self.hand;
    let weapon: &GameWeaponModel = &self.weapon;
    let motion: String = hand.motion.as_ref().map_or_else(
      || String::from("no motion"),
      |motion: &WeaponMotionPlay| match motion.end {
        Some(end) => format!(
          "motion {} {} of {} ms",
          motion.alias,
          now.saturating_sub(motion.started) / 1_000,
          end.saturating_sub(motion.started) / 1_000
        ),
        None => format!("motion {} looping", motion.alias),
      },
    );

    let mut lines: Vec<String> = [
      format!(
        "{} (item {}) {}{}{}",
        hand.entity,
        hand.item.get_raw(),
        hand.state.get_name(),
        if hand.is_zoomed { ", aimed" } else { "" },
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
      format!("dispersion {:.2} degrees", dispersion.to_degrees()),
    ]
    .into();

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
}
