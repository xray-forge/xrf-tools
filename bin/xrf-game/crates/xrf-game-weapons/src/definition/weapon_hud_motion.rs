use crate::definition::hud_motion_definition::HudMotionDefinition;

/// One motion a weapon's hud gives, by what plays it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeaponHudMotion<'a> {
  /// The alias a weapon state plays it by, the `anm_*` key X-Ray names it by in a hud section.
  pub(crate) alias: &'static str,
  /// The field of a hud's `motions` it is written as.
  pub(crate) field: &'static str,
  pub(crate) motion: &'a HudMotionDefinition,
}
