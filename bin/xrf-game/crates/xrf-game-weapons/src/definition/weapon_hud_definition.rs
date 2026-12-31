use xrf_game_definition::Definition;

use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_hud_motions_definition::WeaponHudMotionsDefinition;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// First-person look of a weapon in the player's hands. Weapons with the same model share one.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponHudKind)]
pub struct WeaponHudDefinition {
  /// First-person model, under `models` or X-Ray's `meshes`.
  pub visual: String,
  /// Placement of the hands and the weapon before the eye.
  pub placement: WeaponHudPlacement,
  /// Fire point of the model. Without one the shots show no flame, smoke or flash.
  pub fire_point: Option<WeaponFirePoint>,
  /// Motions of the hands and the weapon.
  pub motions: WeaponHudMotionsDefinition,
  /// Motions of the empty weapon, where they differ. Closing one that was opened empty counts too.
  pub empty_motions: WeaponHudMotionsDefinition,
  /// Motions of the weapon with one round left, where they differ. The shot of the last round is one of them.
  pub last_round_motions: WeaponHudMotionsDefinition,
  /// Whether the motion of a shot plays to its end after the trigger is released.
  #[field(default = true)]
  pub is_full_shot_motion: bool,
}

impl WeaponHudDefinition {
  /// Extension that `visual` may have, which the names of models leave out.
  const MODEL_EXTENSION: &'static str = ".ogf";

  /// Returns the name of the first-person model.
  pub fn get_model(&self) -> &str {
    self.visual.strip_suffix(Self::MODEL_EXTENSION).unwrap_or(&self.visual)
  }
}
