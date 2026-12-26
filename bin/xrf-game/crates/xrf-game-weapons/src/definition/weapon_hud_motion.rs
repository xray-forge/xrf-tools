use crate::definition::hud_motion_definition::HudMotionDefinition;

/// Motion of a weapon's hud, with its alias and its field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeaponHudMotion<'a> {
  /// Alias a weapon state plays the motion by, the `anm_*` key of an X-Ray hud section.
  pub(crate) alias: &'static str,
  /// Field of the hud's `motions` that holds it.
  pub(crate) field: &'static str,
  pub(crate) motion: &'a HudMotionDefinition,
}
