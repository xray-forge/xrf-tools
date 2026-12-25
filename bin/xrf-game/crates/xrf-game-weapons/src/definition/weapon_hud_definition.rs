use xrf_game_definition::Definition;

use crate::definition::weapon_hud_kind::WeaponHudKind;
use crate::definition::weapon_hud_motions_definition::WeaponHudMotionsDefinition;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;

/// How a weapon is drawn in the player's hands. Weapons of one model share one.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponHudKind)]
pub struct WeaponHudDefinition {
  /// Its first-person model, under `meshes`.
  pub visual: String,
  /// Where the hands and the weapon stand before the eye.
  pub placement: WeaponHudPlacement,
  /// Where its model fires from; without one its shots leave no flame, smoke or flash.
  pub fire_point: Option<WeaponFirePoint>,
  /// The motions the hands and the weapon play.
  pub motions: WeaponHudMotionsDefinition,
  /// Whether a shot's motion plays to its end once the trigger is let go.
  #[field(default = true)]
  pub is_full_shot_motion: bool,
}
