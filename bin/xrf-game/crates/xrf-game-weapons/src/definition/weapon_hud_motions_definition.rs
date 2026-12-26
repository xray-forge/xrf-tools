use xrf_game_definition::Definition;

use crate::definition::hud_motion_definition::HudMotionDefinition;
use crate::definition::weapon_hud_motion::WeaponHudMotion;

/// Motions of the hands and a weapon. Each is played where the weapon has that action.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponHudMotionsDefinition {
  /// Drawing the weapon.
  pub draw: Option<HudMotionDefinition>,
  /// Drawing the weapon empty. Defaults to `draw`.
  pub draw_empty: Option<HudMotionDefinition>,
  /// Drawing a double barrel with no round loaded.
  pub draw_0: Option<HudMotionDefinition>,
  /// Drawing a double barrel with one round loaded.
  pub draw_1: Option<HudMotionDefinition>,
  /// Drawing a double barrel with both rounds loaded.
  pub draw_2: Option<HudMotionDefinition>,
  /// Putting the weapon away.
  pub holster: Option<HudMotionDefinition>,
  /// Putting the weapon away empty. Defaults to `holster`.
  pub holster_empty: Option<HudMotionDefinition>,
  /// Putting a double barrel away with no round loaded.
  pub holster_0: Option<HudMotionDefinition>,
  /// Putting a double barrel away with one round loaded.
  pub holster_1: Option<HudMotionDefinition>,
  /// Putting a double barrel away with both rounds loaded.
  pub holster_2: Option<HudMotionDefinition>,
  /// Holding the weapon still.
  pub idle: Option<HudMotionDefinition>,
  /// Holding the weapon still while empty. Defaults to `idle`.
  pub idle_empty: Option<HudMotionDefinition>,
  /// Holding a double barrel still with no round loaded.
  pub idle_0: Option<HudMotionDefinition>,
  /// Holding a double barrel still with one round loaded.
  pub idle_1: Option<HudMotionDefinition>,
  /// Holding a double barrel still with both rounds loaded.
  pub idle_2: Option<HudMotionDefinition>,
  /// Aiming the weapon.
  pub aim: Option<HudMotionDefinition>,
  /// Aiming the weapon while empty. Defaults to `aim`.
  pub aim_empty: Option<HudMotionDefinition>,
  /// Aiming a double barrel with no round loaded.
  pub aim_0: Option<HudMotionDefinition>,
  /// Aiming a double barrel with one round loaded.
  pub aim_1: Option<HudMotionDefinition>,
  /// Aiming a double barrel with both rounds loaded.
  pub aim_2: Option<HudMotionDefinition>,
  /// Raising the weapon to the eye. Without this motion it is raised at once.
  pub aim_start: Option<HudMotionDefinition>,
  /// Raising the weapon to the eye while empty. Defaults to `aim_start`.
  pub aim_start_empty: Option<HudMotionDefinition>,
  /// Lowering the weapon from the eye. Without this motion it is lowered at once.
  pub aim_end: Option<HudMotionDefinition>,
  /// Lowering the weapon from the eye while empty. Defaults to `aim_end`.
  pub aim_end_empty: Option<HudMotionDefinition>,
  /// Firing.
  pub shot: Option<HudMotionDefinition>,
  /// Firing while aiming. Defaults to `shot`.
  pub shot_aimed: Option<HudMotionDefinition>,
  /// Firing the last round. Defaults to the motion of any other shot.
  pub last_shot: Option<HudMotionDefinition>,
  /// Firing the last round while aiming. Defaults to `last_shot`.
  pub last_shot_aimed: Option<HudMotionDefinition>,
  /// Firing a double barrel with one round loaded.
  pub shot_1: Option<HudMotionDefinition>,
  /// Firing a double barrel with both rounds loaded.
  pub shot_2: Option<HudMotionDefinition>,
  /// Reloading.
  pub reload: Option<HudMotionDefinition>,
  /// Reloading while empty. Defaults to `reload`.
  pub reload_empty: Option<HudMotionDefinition>,
  /// Clearing a jam. Without this motion a jam takes a whole reload.
  pub reload_jammed: Option<HudMotionDefinition>,
  /// Loading one barrel of a double barrel.
  pub reload_1: Option<HudMotionDefinition>,
  /// Loading both barrels of a double barrel.
  pub reload_2: Option<HudMotionDefinition>,
  /// Switching the fire mode. Without this motion it is switched at once.
  pub switch_mode: Option<HudMotionDefinition>,
  /// Switching the fire mode while empty. Defaults to `switch_mode`.
  pub switch_mode_empty: Option<HudMotionDefinition>,
  /// Opening a shotgun that loads one round at a time.
  pub open: Option<HudMotionDefinition>,
  /// Loading one round of a shotgun that loads one round at a time.
  pub add_cartridge: Option<HudMotionDefinition>,
  /// Closing a shotgun that loads one round at a time.
  pub close: Option<HudMotionDefinition>,
  /// Closing a shotgun that was opened empty. Defaults to `close`.
  pub close_empty: Option<HudMotionDefinition>,
}

impl WeaponHudMotionsDefinition {
  /// Returns every motion given, with the alias a weapon state plays it by.
  pub(crate) fn list_given(&self) -> impl Iterator<Item = WeaponHudMotion<'_>> {
    [
      ("anm_show", "draw", &self.draw),
      ("anm_show_empty", "draw_empty", &self.draw_empty),
      ("anm_show_0", "draw_0", &self.draw_0),
      ("anm_show_1", "draw_1", &self.draw_1),
      ("anm_show_2", "draw_2", &self.draw_2),
      ("anm_hide", "holster", &self.holster),
      ("anm_hide_empty", "holster_empty", &self.holster_empty),
      ("anm_hide_0", "holster_0", &self.holster_0),
      ("anm_hide_1", "holster_1", &self.holster_1),
      ("anm_hide_2", "holster_2", &self.holster_2),
      ("anm_idle", "idle", &self.idle),
      ("anm_idle_empty", "idle_empty", &self.idle_empty),
      ("anm_idle_0", "idle_0", &self.idle_0),
      ("anm_idle_1", "idle_1", &self.idle_1),
      ("anm_idle_2", "idle_2", &self.idle_2),
      ("anm_idle_aim", "aim", &self.aim),
      ("anm_idle_aim_empty", "aim_empty", &self.aim_empty),
      ("anm_idle_aim_0", "aim_0", &self.aim_0),
      ("anm_idle_aim_1", "aim_1", &self.aim_1),
      ("anm_idle_aim_2", "aim_2", &self.aim_2),
      ("anm_idle_aim_start", "aim_start", &self.aim_start),
      ("anm_idle_aim_start_empty", "aim_start_empty", &self.aim_start_empty),
      ("anm_idle_aim_end", "aim_end", &self.aim_end),
      ("anm_idle_aim_end_empty", "aim_end_empty", &self.aim_end_empty),
      ("anm_shots", "shot", &self.shot),
      ("anm_shots_aim", "shot_aimed", &self.shot_aimed),
      ("anm_shot_l", "last_shot", &self.last_shot),
      ("anm_shots_aim_l", "last_shot_aimed", &self.last_shot_aimed),
      ("anm_shot_1", "shot_1", &self.shot_1),
      ("anm_shot_2", "shot_2", &self.shot_2),
      ("anm_reload", "reload", &self.reload),
      ("anm_reload_empty", "reload_empty", &self.reload_empty),
      ("anm_reload_misfire", "reload_jammed", &self.reload_jammed),
      ("anm_reload_1", "reload_1", &self.reload_1),
      ("anm_reload_2", "reload_2", &self.reload_2),
      ("anm_switch_mode", "switch_mode", &self.switch_mode),
      ("anm_switch_mode_empty", "switch_mode_empty", &self.switch_mode_empty),
      ("anm_open", "open", &self.open),
      ("anm_add_cartridge", "add_cartridge", &self.add_cartridge),
      ("anm_close", "close", &self.close),
      ("anm_close_empty", "close_empty", &self.close_empty),
    ]
    .into_iter()
    .filter_map(|(alias, field, motion)| motion.as_ref().map(|motion| WeaponHudMotion { alias, field, motion }))
  }
}
