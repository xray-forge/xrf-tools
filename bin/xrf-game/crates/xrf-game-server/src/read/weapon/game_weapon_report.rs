use xrf_game_state::{GameHandFrame, GameWeaponModel};
use xrf_game_weapons::WeaponMotionPlay;

/// The player's drawn firearm as `weapon` reads it: what it does and its motion as the frame holds them, its rounds as
/// the HUD's model counts them, and the recoil playing, which only this read shows.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWeaponReport {
  pub(crate) hand: GameHandFrame,
  pub(crate) weapon: GameWeaponModel,
  /// Radians the weapon's recoil climbed and swung the view, zero with none playing.
  pub(crate) recoil: (f32, f32),
}

impl GameWeaponReport {
  /// Names a fire mode by its queue as X-Ray's HUD does: `A` for automatic (a queue of -1),
  /// else the shots a pull fires.
  pub fn format_fire_mode(queue: i8) -> String {
    if queue < 0 {
      String::from("A")
    } else {
      queue.to_string()
    }
  }

  /// Lines of the firearm: what it is and does, its motion, its rounds as the HUD reads them, then any recoil playing.
  pub(crate) fn describe(&self) -> Vec<String> {
    let GameHandFrame { hand, now, dispersion } = &self.hand;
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
        "{} (item {}) {}{}",
        hand.section,
        hand.item.get_raw(),
        hand.state.get_name(),
        if hand.is_zoomed { ", aimed" } else { "" }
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
      format!("ammo {}", weapon.ammo.as_deref().unwrap_or("none")),
      format!("dispersion {:.2} degrees", dispersion.to_degrees()),
    ]
    .into();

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
