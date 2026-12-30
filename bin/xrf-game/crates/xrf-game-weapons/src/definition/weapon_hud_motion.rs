use crate::definition::hud_motion_definition::HudMotionDefinition;
use crate::hud::weapon_action::WeaponAction;

/// Motion of a weapon's hud with its action.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeaponHudMotion<'a> {
  pub(crate) action: WeaponAction,
  pub(crate) motion: &'a HudMotionDefinition,
}
