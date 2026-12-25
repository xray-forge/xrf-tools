use xrf_definition_import::DefinitionImport;
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_inventory::ItemUses;
use xrf_game_weapons::WeaponDefinition;
use xrf_weapon::WeaponAddons;

use crate::fixtures::combat_fixtures::RIFLE_DEFINITIONS;
use crate::spawn::game_definitions::GameDefinitions;

/// A drug doing everything a consumable's section can say, and an item sharing a booster with it.
const SYSTEM: &str = "\
[panacea]
class = S_FOOD
eat_health = 0.1
eat_power = 0.1
eat_satiety = 0.1
eat_radiation = -0.1
eat_alcohol = 0.1
wounds_heal_perc = 0.1
max_uses = 3
remove_after_use = false
use_sound = interface\\inv_pills
boost_time = 5
boost_health_restore = 0.1
boost_power_restore = 0.1
boost_radiation_restore = 0.1
boost_bleeding_restore = 0.1
boost_max_weight = 10
boost_radiation_protection = 0.1
boost_telepat_protection = 0.1
boost_chemburn_protection = 0.1
boost_burn_immunity = 0.1
boost_shock_immunity = 0.1
boost_radiation_immunity = 0.1
boost_telepat_immunity = 0.1
boost_chemburn_immunity = 0.1
boost_explosion_immunity = 0.1
boost_strike_immunity = 0.1
boost_fire_wound_immunity = 0.1
boost_wound_immunity = 0.1

[well]
class = S_FOOD
max_uses = 255
boost_time = 5
boost_health_restore = 0.2
";

/// Reads the definitions of `files` for the sections of `system`, answering each issue as it is shown.
fn read(files: Vec<DefinitionSource>, system: Option<&ConfigFile>) -> (GameDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer { files }]);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

/// Imports `system` and reads what is written.
fn import(system: &str) -> (DefinitionImport, GameDefinitions, Vec<String>) {
  let config: ConfigFile = ConfigFile::parse("system.ltx", system).expect("the configs");
  let import: DefinitionImport = DefinitionImport::read(config.get_ltx()).expect("imported");
  let files: Vec<DefinitionSource> = import
    .files
    .iter()
    .map(|file| DefinitionSource {
      path: file.path.clone(),
      bytes: file.text.clone().into_bytes(),
    })
    .collect();
  let (definitions, issues) = read(files, Some(&config));

  (import, definitions, issues)
}

#[test]
fn reads_everything_an_import_writes_with_no_issue() {
  let (import, definitions, issues) = import(SYSTEM);
  let usage = |name: &str| {
    definitions
      .items
      .get(name)
      .and_then(|item| item.usage.clone())
      .expect("a use")
  };
  let find = |name: &str| definitions.effects.find(name).expect("an effect");

  assert!(import.notes.is_empty() && issues.is_empty(), "{issues:?}");
  // One made at once, and one for each of X-Ray's 17 boosters.
  assert_eq!(usage("panacea").effects.len(), 18);
  assert_eq!(definitions.effects.len(), 19);
  assert_eq!(usage("well").uses, ItemUses::Unlimited);
  assert!(
    definitions
      .effects
      .is_same_stack(find("panacea_boost_health_restore"), find("well_boost_health_restore")),
    "a booster replaces another item's of its kind"
  );
}

/// A shotgun saying everything a firearm's section can of how it fires, and a round of a dotted name.
const SHOTGUN: &str = "\
[wpn_spas12]
class = WP_ASHTG
ammo_class = ammo_12.70_buck
ammo_mag_size = 8
rpm = 120
rpm_mode_2 = 300
fire_modes = 1, 2, -1
cycle_down = true
tri_state_reload = on
bas_state_reload = on
hit_power = 0.4, 0.3, 0.2, 0.1
hit_impulse = 90
fire_distance = 50
bullet_speed = 300
ap_modifier = 2
hit_probability_gd_novice = 0.8
fire_dispersion_base = 1
fire_dispersion_condition_factor = 5
crosshair_inertion = 6
PDM_disp_base = 0.5
PDM_disp_vel_factor = 2
PDM_disp_accel_factor = 2
PDM_disp_crouch = 0.9
PDM_disp_crouch_no_acc = 0.8
PDM_disp_buckshot = 0.7
cam_relax_speed = -5
cam_dispersion = 4
cam_dispersion_inc = 1
cam_dispersion_frac = 0.5
cam_max_angle = 20
cam_max_angle_horz = 10
cam_step_angle_horz = 2
cam_return = 0
zoom_cam_relax_speed = 4
zoom_cam_dispersion = 3
zoom_cam_dispersion_inc = 0.5
zoom_cam_dispersion_frac = 0.4
zoom_cam_max_angle = 15
zoom_cam_max_angle_horz = 8
zoom_cam_step_angle_horz = 1
misfire_start_condition = 0.8
misfire_end_condition = 0.1
misfire_start_prob = -0.001
misfire_end_prob = 0.1
condition_shot_dec = 0.002
condition_queue_shot_dec = 0.003
modular_attachments = true
scope_status = 2
scope_name = wpn_addon_scope_x2.7
scope_x = 47
scope_y = -1
silencer_status = 1
grenade_launcher_status = 0

[wpn_addon_scope_x2.7]
class = WP_SCOPE

[ammo_12.70_buck]
class = AMMO_S
box_size = 10
k_dist = 0.9
k_disp = 5
k_cam_dispersion = 1.1
k_hit = 1.2
k_impulse = 1.3
k_bullet_speed = 0.8
k_ap = 0.1
buck_shot = 9
impair = 1.5
allow_ricochet = false
can_be_unlimited = false
";

#[test]
fn reads_every_field_of_a_firearm_and_a_round_an_import_writes() {
  let (import, definitions, issues) = import(SHOTGUN);
  let shotgun: &WeaponDefinition = &definitions.weapons.get("wpn_spas12").expect("read").definition;

  assert!(
    import.notes.is_empty() && issues.is_empty(),
    "{:?} {issues:?}",
    import.notes
  );
  // Everything is written away from its default, so a field spelt wrong in the import is a warning above.
  assert_eq!(shotgun.recoil.relax_speed, 5.0);
  assert_eq!(shotgun.zoom_recoil.step_horizontal, Some(1.0));
  assert_eq!(
    definitions
      .weapons
      .get_ammo()
      .get("ammo_12.70_buck")
      .map(|it| it.pellets),
    Some(9)
  );
  assert_eq!(
    definitions.items.get_ammo_classes("wpn_spas12"),
    ["ammo_12.70_buck"],
    "supplies bring its ammo by section"
  );
  assert_eq!(
    definitions.weapons.get("wpn_spas12").map(|weapon| &weapon.addons),
    Some(&WeaponAddons::read(
      ConfigFile::parse("system.ltx", SHOTGUN).expect("the configs").get_ltx(),
      "wpn_spas12",
      &mut |key, problem| panic!("{key} {problem}"),
    )),
    "the addons every other viewer reads of the section"
  );
}

#[test]
fn warns_of_a_firearm_with_no_fire_and_of_a_weapon_no_item_is() {
  let (_, issues) = read(
    vec![DefinitionSource {
      path: String::from("weapons.ltx"),
      bytes: format!("[item.wpn_ak47]\nclass = WP_AK74\nweight = 3\ncost = 1\n\n{RIFLE_DEFINITIONS}").into_bytes(),
    }],
    None,
  );

  assert_eq!(
    issues,
    [
      "weapons.ltx:1: warning: [item.wpn_ak47]: is a firearm with no weapon definition, so it does not fire",
      "weapons.ltx:6: warning: [weapon.wpn_ak74]: is no item's, so nothing in the game fires by it",
    ]
  );
}
