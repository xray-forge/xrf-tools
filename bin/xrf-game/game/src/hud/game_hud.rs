use xrf_game_developer::{DeveloperCrosshair, DeveloperHud};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// The player's heads-up display, built from a frame on the main thread: the wire crosshair while a firearm is drawn
/// and not aimed, and a text readout of its rounds loaded and carried, fire mode and ammo.
pub(crate) struct GameHud;

impl GameHud {
  /// Builds the HUD of `weapon`, the frame's drawn firearm, with the crosshair from `config` opened by its dispersion
  /// through a lens whose half width has `half_width_tangent`; `None` with none drawn.
  pub(crate) fn create(
    weapon: Option<&GameWeaponFrame>,
    (config, half_width_tangent): (&GameCrosshairConfig, f32),
  ) -> Option<DeveloperHud> {
    let weapon: &GameWeaponFrame = weapon?;
    let crosshair: Option<DeveloperCrosshair> = (!weapon.hand.is_zoomed).then(|| DeveloperCrosshair {
      radius: config.get_radius((weapon.dispersion, half_width_tangent)),
      length: config.length,
      color: config.get_rgba(),
    });
    let rounds: String = match weapon.fire_mode {
      Some(mode) => format!("{}/{} {}", weapon.rounds, weapon.carried, Self::format_fire_mode(mode)),
      None => format!("{}/{}", weapon.rounds, weapon.carried),
    };

    Some(DeveloperHud {
      crosshair,
      readout: [Some(rounds), weapon.ammo.clone()].into_iter().flatten().collect(),
    })
  }

  /// Names a fire mode by its queue as X-Ray's HUD does: `A` for automatic (a queue of -1), else the shots a pull fires.
  pub(crate) fn format_fire_mode(queue: i8) -> String {
    if queue < 0 {
      String::from("A")
    } else {
      queue.to_string()
    }
  }
}
