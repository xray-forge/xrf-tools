use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_config::{ConfigFile, ConfigIssues, Severity};
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_contract::fixtures::sound_fixtures::sound_names;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};

use crate::config::weapon_configs::WeaponConfigs;
use crate::definition::ammo_definition::AmmoDefinition;
use crate::definition::weapon_attachment_definition::WeaponAttachmentDefinition;
use crate::definition::weapon_definition::WeaponDefinition;
use crate::definition::weapon_definitions::WeaponDefinitions;
use crate::definition::weapon_hud_definition::WeaponHudDefinition;
use crate::hud::hands_motion::HandsMotion;
use crate::hud::hands_motions::HandsMotions;

/// Sounds that [`DEFINITIONS`] names.
const SOUNDS: [&str; 14] = [
  "generic_draw",
  "ak74_shot",
  "ak74_suppressed",
  "generic_empty",
  "ak74_reload",
  "ak74_reload_empty",
  "ak74_first",
  "bm16_reload",
  "bm16_reload_one",
  "spas12_open",
  "spas12_add",
  "spas12_close",
  "f1_pin",
  "knife_strike",
];

pub(crate) const RIFLE: &str = "wpn_ak74";
pub(crate) const SHOTGUN: &str = "wpn_toz34";
/// Pump shotgun that loads single cartridges, with a tube of four.
pub(crate) const PUMP: &str = "wpn_spas12";
/// Launcher of a tube of two, whose rounds launch [`GRENADE`].
pub(crate) const LAUNCHER: &str = "wpn_rg6";
pub(crate) const ROUND: &str = "ammo_vog";
pub(crate) const GRENADE: &str = "vog";
/// Rifle with a second attack built in, which launches [`GRENADE`].
pub(crate) const GROZA: &str = "wpn_groza";
/// Attachment that gives the rifle a second attack, which launches [`GRENADE`].
pub(crate) const UNDERBARREL: &str = "underbarrel";
/// Grenade that is thrown, farther the longer it is held.
pub(crate) const F1: &str = "grenade_f1";
/// Bolt that is thrown without end, by the trigger alone.
pub(crate) const BOLT: &str = "bolt";
/// Knife that slashes by the trigger and stabs as its second attack.
pub(crate) const KNIFE: &str = "wpn_knife";
/// Attachment whose second attack stabs.
pub(crate) const BAYONET: &str = "bayonet";
pub(crate) const RIFLE_HUD: &str = "wpn_ak74_hud";
/// Attachment that suppresses the shots.
pub(crate) const SUPPRESSOR: &str = "suppressor";
/// Scope of eight times, which zooms out to twice in two steps.
pub(crate) const SCOPE: &str = "scope";
/// Two ammo types of the rifle, 30 to a box, and one of the shotgun, 10 to a box.
pub(crate) const FMJ: &str = "ammo_5_45x39_fmj";
pub(crate) const AP: &str = "ammo_5_45x39_ap";
pub(crate) const BUCK: &str = "ammo_12x70_buck";

pub(crate) const SYSTEM: &str = "\
[wpn_ak74]

[ammo_5_45x39_fmj]

[ammo_5_45x39_ap]

[ammo_12x70_buck]

[wpn_rg6]

[ammo_vog]

[actor]
disp_base = 0.5
disp_aim = 0.1
disp_vel_factor = 1
disp_accel_factor = 0.5
disp_crouch_factor = -0.25
disp_crouch_no_acc_factor = -0.5
";

pub(crate) const DEFINITIONS: &str = "\
[weapon.wpn_ak74]
gun.ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
gun.magazine_size = 30
gun.fire.rate = 600
gun.fire.burst_rate = 1200
gun.fire.modes = single, 3, automatic
gun.bullet.speed = 900
gun.bullet.distance = 600
gun.bullet.hit_power = 0.6
gun.bullet.impulse = 120
gun.bullet.armor_piercing_factor = 1.5
gun.bullet.hit_probability = 0.8
gun.dispersion.base = 0.5
gun.dispersion.worn_factor = 2
gun.dispersion.crosshair_time = 2
gun.dispersion.holder.base = 2
gun.recoil.relax_speed = 10
gun.recoil.dispersion = 0.5
gun.recoil.dispersion_increment = 0.1
gun.recoil.dispersion_fraction = 1
gun.recoil.max_vertical = 2
gun.recoil.max_horizontal = 50
gun.recoil.step_horizontal = 1
gun.recoil.is_returning = false
gun.aim_recoil.dispersion = 0.25
gun.misfire.start_condition = 0.7
gun.misfire.end_condition = 0.1
gun.misfire.start_probability = 0.01
gun.misfire.end_probability = 0.2
gun.wear.first_shot = 0.001
hud = wpn_ak74_hud
hud_field_of_view = 41.5
aim.hands_time = 0.2
sight.magnification = 1.5
gun.muzzle.flame = weapons\\generic_weapon05
gun.muzzle.smoke = weapons\\generic_shoot_00
gun.muzzle.light.color = 0.6, 0.5, 0.3
gun.muzzle.light.range = 3
gun.muzzle.light.color_spread = 0.05
gun.muzzle.light.range_spread = 0.5
gun.muzzle.light.time = 0.2
sounds.draw = generic_draw
sounds.shot = ak74_shot
sounds.suppressed_shot = ak74_suppressed
sounds.empty_click = generic_empty
sounds.reload = ak74_reload
sounds.reload_empty = ak74_reload_empty
sounds.player.first_shot = ak74_first
sounds.switch_attack = generic_draw
fitted_secondary.hud = wpn_ak74_hud_fitted
fitted_secondary.secondary_hud = wpn_ak74_hud_secondary
fitted_secondary.sounds.reload = ak74_reload_empty

[weapon.wpn_toz34]
gun.ammo = ammo_12x70_buck
gun.magazine_size = 2
gun.fire.rate = 300
gun.fire.modes = single
gun.bullet.speed = 0
gun.bullet.distance = 0
gun.bullet.hit_power = 0
gun.bullet.impulse = 0
gun.dispersion.base = 0
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 0.5
gun.misfire.end_probability = 0.1
gun.wear.first_shot = 0.002
gun.wear.next_shot = 0.004
hud = wpn_toz34_hud
aim.is_enabled = false
sounds.reload = bm16_reload
sounds.reload_one = bm16_reload_one

[weapon.wpn_spas12]
gun.ammo = ammo_12x70_buck
gun.magazine_size = 4
gun.fire.rate = 120
gun.fire.modes = single
gun.reload.is_by_round = true
gun.bullet.speed = 0
gun.bullet.distance = 0
gun.bullet.hit_power = 0
gun.bullet.impulse = 0
gun.dispersion.base = 0
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 0.5
gun.misfire.end_probability = 0.1
gun.wear.first_shot = 0.002
hud = wpn_spas12_hud
aim.is_enabled = false
sounds.open = spas12_open
sounds.add_cartridge = spas12_add
sounds.close = spas12_close

[weapon.wpn_rg6]
gun.ammo = ammo_vog
gun.magazine_size = 2
gun.fire.rate = 120
gun.fire.modes = single
gun.launch.speed = 32
gun.launch.is_drop_compensated = true
gun.dispersion.base = 1
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 0.5
gun.misfire.end_probability = 0.1
gun.wear.first_shot = 0.002
hud = wpn_spas12_hud

[weapon.wpn_groza]
gun.ammo = ammo_5_45x39_fmj
gun.magazine_size = 20
gun.fire.rate = 600
gun.fire.modes = automatic
gun.bullet.speed = 900
gun.bullet.distance = 600
gun.bullet.hit_power = 0.6
gun.bullet.impulse = 120
gun.dispersion.base = 0.5
gun.recoil.relax_speed = 10
gun.recoil.dispersion = 0.5
gun.recoil.max_vertical = 2
gun.recoil.max_horizontal = 50
gun.recoil.step_horizontal = 1
gun.misfire.start_condition = 0.7
gun.misfire.end_probability = 0.2
gun.wear.first_shot = 0.001
hud = wpn_ak74_hud
hud_field_of_view = 50
aim.hands_time = 0.3
sight.magnification = 1.2
secondary = underbarrel_built_in

[weapon.underbarrel]
gun.ammo = ammo_vog
gun.magazine_size = 1
gun.fire.rate = 60
gun.fire.modes = single
gun.launch.speed = 77
gun.launch.is_drop_compensated = true
gun.reload.is_automatic = true
gun.dispersion.base = 1
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 1
gun.misfire.end_probability = 1
gun.wear.first_shot = 0.01
sounds.shot = ak74_shot
sounds.reload = ak74_reload

[weapon.underbarrel_built_in]
gun.ammo = ammo_vog
gun.magazine_size = 1
gun.fire.rate = 60
gun.fire.modes = single
gun.launch.speed = 76
gun.dispersion.base = 1
gun.recoil.relax_speed = 0
gun.recoil.dispersion = 0
gun.recoil.max_vertical = 0
gun.recoil.max_horizontal = 0
gun.recoil.step_horizontal = 0
gun.misfire.start_condition = 1
gun.misfire.end_probability = 0
gun.wear.first_shot = 0
sight.magnification = 2

[weapon_attachment.underbarrel]
secondary = underbarrel

[weapon_attachment.suppressor]
is_suppressing = true

[weapon_attachment.scope]
sight.magnification = 8
sight.zoom.least_magnification = 2
sight.zoom.steps = 2

[weapon_hud.wpn_ak74_hud]
visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud
placement.hands.position = 0.02, -0.01, 0.15
placement.hands.orientation = 2, 1, 0
placement.item.position = -0.003, 0.011, 0.008
placement.item.orientation = -0.5, 0.7, 0
placement.aim_offset.position = -0.07, 0.05, -0.19
placement.aim_offset.rotation = 0.03, 0.02, 0
fire_point.offset = 0, 0.042, 0.684
motions.idle.motion = hand_idle
motions.aim.motion = hand_aim
motions.reload.motion = hand_reload
motions.reload.item_motion = wpn_reload
motions.reload.speed = 2
motions.reload.early_end = 0.1
motions.shot.motion = hand_shoot
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide

[weapon_hud.wpn_ak74_hud_fitted]
visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud
motions.idle.motion = hand_idle_doun
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.reload.motion = hand_reload
motions.shot.motion = hand_shoot
motions.secondary_strike.motion = hand_stab

[weapon_hud.wpn_ak74_hud_secondary]
visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74_hud
motions.idle.motion = hand_idle
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.reload.motion = hand_reload2
motions.shot.motion = hand_shoot
motions.switch_attack.motion = hand_close

[weapon_hud.wpn_toz34_hud]
visual = dynamics\\weapons\\wpn_bm16\\wpn_bm16_hud
motions.idle.motion = hand_idle
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.shot.motion = hand_shoot
motions.reload.motion = hand_reload
motions.reload_one.motion = hand_add
empty_motions.idle.motion = hand_idle_doun
empty_motions.reload.motion = hand_reload2
last_round_motions.shot.motion = hand_close

[weapon_hud.wpn_spas12_hud]
visual = dynamics\\weapons\\wpn_spas12\\wpn_spas12_hud
motions.idle.motion = hand_idle
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.shot.motion = hand_shoot
motions.open.motion = hand_open
motions.add_cartridge.motion = hand_add
motions.close.motion = hand_close
empty_motions.close.motion = hand_shoot

[damage_type.bullet]

[damage_type.cut]

[ammo.ammo_5_45x39_fmj]
damage_type = bullet
wear_factor = 1

[ammo.ammo_5_45x39_ap]
damage_type = bullet
distance_factor = 1.2
dispersion_factor = 0.8
camera_dispersion_factor = 2
hit_factor = 1.1
speed_factor = 1.05
wear_factor = 2
armor_piercing = 0.3

[ammo.ammo_12x70_buck]
damage_type = bullet
wear_factor = 1.5
pellets = 8
is_ricochet_allowed = false
can_be_unlimited = false

[ammo.ammo_vog]
projectile = vog

[weapon.grenade_f1]
hud = grenade_f1_hud
throw.speed = 25
throw.charge.start_speed = 10
throw.charge.full_speed = 30
throw.charge.time = 1
sounds.throw_start = f1_pin

[weapon.bolt]
hud = bolt_hud
throw.speed = 20
throw.is_unlimited = true

[weapon_hud.grenade_f1_hud]
; Without a motion to idle or holster, so a throw that is taken back must end its own.
visual = dynamics\\weapons\\wpn_grenades\\wpn_f1_hud
motions.draw.motion = hand_draw
motions.throw_start.motion = hand_pull
motions.throw_hold.motion = hand_idle_doun
motions.throw.motion = hand_throw

[weapon_hud.bolt_hud]
visual = dynamics\\devices\\dev_bolt\\dev_bolt_hud
motions.idle.motion = hand_idle
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide

[weapon.wpn_knife]
hud = wpn_knife_hud
secondary = knife_stab
sounds.strike = knife_strike
strike.hit.damage_type = cut
strike.hit.power = 1
strike.hit.impulse = 10
strike.hit.direction = 0, 0, 1
strike.reach.distance = 1.7
strike.reach.min_yaw = -0.4
strike.reach.max_yaw = 0.4
strike.max_targets = 3
strike.next_target_share = 0.75

[weapon.knife_stab]
strike.hit.damage_type = cut
strike.hit.power = 3
strike.hit.impulse = 100
strike.hit.direction = 0, 0, 1
strike.reach.distance = 1.25

[weapon.bayonet_stab]
strike.hit.damage_type = cut
strike.hit.power = 2
strike.hit.impulse = 50
strike.hit.direction = 0, 0, 1
strike.reach.distance = 2
sounds.strike = knife_strike

[weapon_attachment.bayonet]
secondary = bayonet_stab

[weapon_hud.wpn_knife_hud]
; Only the first strike has a mark and a motion that draws the knife back.
visual = dynamics\\weapons\\wpn_knife\\wpn_knife_hud
motions.idle.motion = hand_idle
motions.draw.motion = hand_draw
motions.holster.motion = hand_hide
motions.strike.motion = hand_slash
motions.strike_end.motion = hand_slash_end
motions.secondary_strike.motion = hand_stab

";

pub(crate) fn hands() -> HandsMotions {
  HandsMotions::new([
    (String::from("hand_draw"), motion(0.5, true)),
    (String::from("hand_hide"), motion(0.4, true)),
    (String::from("hand_idle"), motion(2.0, false)),
    (String::from("hand_idle_doun"), motion(1.0, false)),
    (String::from("hand_reload"), motion(3.0, true)),
    (String::from("hand_reload2"), motion(1.5, true)),
    (String::from("hand_shoot"), motion(0.2, true)),
    (String::from("hand_open"), motion(0.5, true)),
    (String::from("hand_add"), motion(0.3, true)),
    (String::from("hand_close"), motion(0.4, true)),
    (String::from("hand_pull"), motion(0.3, true)),
    (
      String::from("hand_throw"),
      HandsMotion {
        marks: vec![(String::from("throw"), 0.2)],
        ..motion(0.6, true)
      },
    ),
    (
      String::from("hand_slash"),
      HandsMotion {
        marks: vec![(String::from("hit"), 0.1)],
        ..motion(0.4, true)
      },
    ),
    (String::from("hand_slash_end"), motion(0.2, true)),
    (
      String::from("hand_stab"),
      HandsMotion {
        marks: Vec::new(),
        ..motion(0.3, true)
      },
    ),
  ])
}

pub(crate) fn motion(length: f32, is_stopped_at_end: bool) -> HandsMotion {
  HandsMotion {
    length,
    speed: 1.0,
    is_stopped_at_end,
    marks: vec![(String::from("reload"), 1.25)],
  }
}

pub(crate) fn configs() -> WeaponConfigs {
  configs_of(DEFINITIONS)
}

/// Creates the configs of `definitions`, [`DEFINITIONS`] or a variant of them.
pub(crate) fn configs_of(definitions: &str) -> WeaponConfigs {
  let system: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("parsed");
  let (definitions, issues) = read_definitions(definitions);

  assert!(issues.is_empty(), "{issues:?}");

  WeaponConfigs::read(&system, &definitions, "actor", &hands(), &mut ConfigIssues::default())
}

/// Reads `definitions`, with an entity for each weapon and round of [`DEFINITIONS`]. Returns the weapons and the text
/// of each failure.
pub(crate) fn read_definitions(definitions: &str) -> (WeaponDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<WeaponDefinition>()
      .with::<AmmoDefinition>()
      .with::<WeaponAttachmentDefinition>()
      .with::<WeaponHudDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("weapons.ltx"),
        // The entities stand last, so a test's lines keep their numbers.
        bytes: format!("{definitions}\n{}", list_entities()).into_bytes(),
      }],
    }],
  )
  .with_others(sound_names(&SOUNDS));
  let weapons: WeaponDefinitions = WeaponDefinitions::read(
    &mut loader,
    // No entity is a second attack.
    &refer_to_all(
      &["[weapon.underbarrel", "[weapon.knife_stab", "[weapon.bayonet_stab"]
        .into_iter()
        .fold(String::from(definitions), |text, header| text.replace(header, "[")),
    ),
    &refer_to_all(definitions),
    &refer_to_all(definitions),
    |entity| [GRENADE, F1, BOLT].contains(&entity.as_str()),
  );

  let failures: Vec<String> = loader
    .finish()
    .iter()
    .filter(|issue| issue.severity == Severity::Failure)
    .map(ToString::to_string)
    .collect();

  (weapons, failures)
}

/// Returns a header for each entity that [`DEFINITIONS`] names or makes.
fn list_entities() -> String {
  [
    "wpn_ak74",
    "ammo_5_45x39_fmj",
    "ammo_5_45x39_ap",
    "ammo_12x70_buck",
    GROZA,
    ROUND,
    GRENADE,
    F1,
    BOLT,
    KNIFE,
  ]
  .map(|entity| format!("[entity.{entity}]\n"))
  .concat()
}
