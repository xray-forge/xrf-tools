use xrf_definition::DefinitionIssue;
use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[wpn_ak74]
class = WP_AK74
ammo_class = ammo_5.45x39_ap, ammo_lost
ammo_mag_size = 30
rpm = 570
rpm_mode_2 = 570
fire_modes = 1, 0, 3, -1
tri_state_reload = on
hit_power = 0.31, 0.31, 0.3, 0.2
hit_impulse = 100
fire_distance = 200
bullet_speed = 550
fire_dispersion_base = 0.33
crosshair_inertion = 5.91
PDM_disp_base = 0.5
PDM_disp_vel_factor = 1
cam_relax_speed = -10
cam_dispersion = 1
cam_dispersion_frac = 0.7
cam_max_angle = 50
cam_max_angle_horz = 5
cam_step_angle_horz = 0.35
cam_return = 1
zoom_cam_dispersion = 0.9
zoom_cam_max_angle = 50
misfire_start_condition = 0.6
misfire_end_prob = 0.043
condition_shot_dec = 0.001
condition_queue_shot_dec = 0.001
scope_status = 2
scopes_sect = scope_ak74, scope_lost
silencer_status = 1
grenade_launcher_status = 2
grenade_launcher_name = wpn_addon_lost
grenade_launcher_x = 114
grenade_launcher_y = 21
hud = wpn_ak74_hud
hud_fov = 0.5
motion_mark_reload = filled
zoom_enabled = true
zoom_rotate_time = 0.5
flame_particles = weapons\\flame
light_color = 1.3, 0.5, 0.3
light_range = 5
light_time = 0.2
light_var_color = 0
light_var_range = 0.5
snd_shoot = ak74_shot_layers
snd_empty = weapons\\empty, 0.7
snd_empty1 = weapons\\empty_1, 0.5
snd_shoot_actor_first = weapons\\first

[ak74_shot_layers]
snd_1_layer = weapons\\shot
snd_1_layer1 = weapons\\shot_1
snd_2_layer = weapons\\tail, 0.4

[wpn_ak74_hud]
item_visual = weapons\\ak74_hud.ogf
hands_position = 9, 9, 9
hands_position_16x9 = 0.02, -0.01, 0.15
hands_orientation_16x9 = 0, 0, 0
item_position = -0.003, 0.011, 0
attach_place_idx = 1
aim_hud_offset_pos_16x9 = 0, 0.1, 0
aim_hud_offset_rot_16x9 = 0.03, 0, 0
fire_bone = muzzle
fire_point = 0, 0.042, 0.684
anm_reload = ak74_reload, wpn_reload, 1.5, 0.1
anm_shots = ak74_shot, ak74_shot
anm_bore = ak74_bore
anm_show =

[scope_ak74]
scope_name = wpn_addon_scope_x2.7
scope_x = 47
scope_y = 0

[wpn_addon_scope_x2.7]
class = WP_SCOPE

[ammo_5.45x39_ap]
class = AMMO_S
k_dist = 1
k_ap = 0.65
buck_shot = 1
impair = 1.2

[wpn_knife]
class = WP_KNIFE
ammo_class = ammo_5.45x39_ap

[wpn_broken]
class = WP_BM16
rpm = 0
";

fn text(import: &XrayDefinitionImport, path: &str) -> String {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the file")
}

#[test]
fn writes_what_firearms_and_rounds_say_away_from_the_games_defaults() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let firearms: String = text(&import, "weapons/firearms.ltx");
  let (rifle, broken) = firearms.split_once("\n[weapon.wpn_broken").expect("both firearms");

  assert_eq!(
    text(&import, "weapons/ammo.ltx"),
    "[ammo.ammo_5_45x39_ap]\ndamage_type = bullet\narmor_piercing = 0.65\nwear_factor = 1.2\n"
  );
  assert_eq!(
    rifle,
    "\
[weapon.wpn_ak74]
hud = wpn_ak74_hud
hud_field_of_view = 41.5

[weapon.wpn_ak74.gun]
is_suppressed = true
ammo = ammo_5_45x39_ap
magazine_size = 30

[weapon.wpn_ak74.gun.fire]
rate = 570
modes = single, 3, automatic

[weapon.wpn_ak74.gun.reload]
mark = filled

[weapon.wpn_ak74.gun.bullet]
speed = 550
distance = 200
hit_power = 0.31
impulse = 100

[weapon.wpn_ak74.gun.dispersion]
base = 0.33
holder.base = 0.5

[weapon.wpn_ak74.gun.recoil]
relax_speed = 10
dispersion = 1
max_vertical = 50
max_horizontal = 5
step_horizontal = 0.35

[weapon.wpn_ak74.gun.aim_recoil]
dispersion = 0.9

[weapon.wpn_ak74.gun.misfire]
start_condition = 0.6
end_probability = 0.043

[weapon.wpn_ak74.gun.wear]
first_shot = 0.001

[weapon.wpn_ak74.aim]
hands_time = 0.5

[weapon.wpn_ak74.gun.muzzle]
flame = weapons\\flame
light.color = 1.3, 0.5, 0.3
light.range = 5
light.time = 0.2
light.range_spread = 0.5

[weapon.wpn_ak74.gun.suppressed_muzzle]
flame = weapons\\flame
light.color = 1.3, 0.5, 0.3
light.range = 5
light.time = 0.2
light.range_spread = 0.5

[weapon.wpn_ak74.sounds]
shot = weapons.shot
empty_click = weapons.empty
player.first_shot = weapons.first
"
  );
  assert_eq!(
    text(&import, "sounds/named/weapons.ltx"),
    "\
[sound.weapons.empty]
files = sounds\\weapons\\empty.ogg, sounds\\weapons\\empty_1.ogg
volume = 0.7
noise_distance = 210

[sound.weapons.first]
files = sounds\\weapons\\first.ogg

[sound.weapons.shot]
files = sounds\\weapons\\shot.ogg, sounds\\weapons\\shot_1.ogg
layers.tail = { files = [sounds\\weapons\\tail.ogg], volume = 0.4 }
"
  );
  assert_eq!(
    text(&import, "weapons/huds.ltx"),
    "\
[weapon_hud.wpn_ak74_hud]
visual = weapons\\ak74_hud.ogf

[weapon_hud.wpn_ak74_hud.placement]
hands.position = 0.02, -0.01, 0.15
item.position = -0.003, 0.011, 0
aim_offset.position = 0, 0.1, 0
aim_offset.rotation = 0.03, 0, 0
anchor = 1

[weapon_hud.wpn_ak74_hud.fire_point]
bone = muzzle
offset = 0, 0.042, 0.684

[weapon_hud.wpn_ak74_hud.motions]
shot.motion = ak74_shot
reload.motion = ak74_reload
reload.item_motion = wpn_reload
reload.speed = 1.5
reload.early_end = 0.1
"
  );
  assert!(
    broken.contains(".gun]\nmagazine_size = 1\n") && broken.contains("\nmodes = single\n"),
    "{broken}"
  );

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for note in [
    "[wpn_ak74] ammo_class: 'ammo_lost' is no ammo section, so it is left out",
    "[wpn_ak74] hit_power: differs by difficulty, and the hardest one's 0.31 is written for all",
    "[wpn_ak74] fire_modes: '0' is no count of shots, so it is left out",
    "[wpn_ak74] scope_name: of [scope_lost] is missing, so no attachment is written of it",
    "[wpn_ak74]: takes the addon 'wpn_addon_lost', which is no item, so it is left out",
    "[wpn_ak74] snd_empty: plays one layer's sounds at different volumes, so all are written at 0.7",
    "[wpn_ak74_hud] item_orientation: is no three numbers, so it is written as nothing",
    "[wpn_ak74_hud] anm_show: names no motion, so it is left out",
    "[wpn_broken] hud: names no hud section, so the game refuses it until its `hud` is written",
    "[wpn_knife] hud: names no hud section, so nobody holds it",
    "[wpn_broken] ammo_class: names no ammo, so the game refuses it until its `ammo` is written",
    "[wpn_broken] rpm: fires nothing, so it is written as 600",
    "[wpn_broken] bullet_speed: is missing, so it is written as 0",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }

  let failures: Vec<String> = import
    .issues
    .iter()
    .filter(|issue| issue.key.as_ref().is_some_and(|key| key.name == "wpn_broken"))
    .map(DefinitionIssue::describe)
    .collect();

  assert!(
    failures.contains(&String::from(
      "[weapon.wpn_broken] hud: is missing, and an entity is this weapon"
    )),
    "what the game refuses is told of the written files: {failures:#?}"
  );
}

const PULLS: &str = "\
[wpn_pm]
class = WP_PM
hud = wpn_pm_hud

[wpn_vss]
class = WP_VAL

[wpn_usp]
class = WP_USP45

[wpn_spas12]
class = WP_ASHTG
fire_modes = 1, -1
tri_state_reload = on

[wpn_pump]
class = WP_SHOTG
fire_modes = 1, -1
tri_state_reload = on

[wpn_bm16]
class = WP_BM16
hud = wpn_bm16_hud
bas_state_reload = on
snd_reload = both
snd_reload_1 = one
snd_reload_empty = never
snd_reload_actor = never

[wpn_pm_hud]
anm_idle = idle
anm_idle_empty = idle_empty
anm_shot_l = last
anm_shots_aim = aimed
anm_shots_aim_l = aimed

[wpn_bm16_hud]
anm_idle_0 = idle_0
anm_idle_1 = idle
anm_idle_2 = idle
anm_idle_aim_1 = aim_1
anm_shot_1 = shot_1
anm_shot_2 = shot_2
anm_reload_1 = reload_1
anm_reload_2 = reload_2
";

#[test]
fn an_xray_class_becomes_the_modes_the_reload_and_the_motions_it_had_in_code() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", PULLS).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let firearms: String = text(&import, "weapons/firearms.ltx");
  let fields: Vec<&str> = firearms
    .lines()
    .filter(|line| {
      ["modes", "is_by_round", "is_empty_close"]
        .iter()
        .any(|field| line.starts_with(field))
        || line.ends_with(".fire]")
    })
    .collect();

  assert_eq!(
    fields,
    [
      "[weapon.wpn_pm.gun.fire]",
      "modes = single",
      "[weapon.wpn_vss.gun.fire]",
      "modes = automatic",
      "[weapon.wpn_usp.gun.fire]",
      "modes = single",
      "[weapon.wpn_spas12.gun.fire]",
      "modes = single, automatic",
      "is_by_round = true",
      "[weapon.wpn_pump.gun.fire]",
      "modes = single",
      "is_by_round = true",
      "[weapon.wpn_bm16.gun.fire]",
      "modes = single",
    ],
    "a rifle alone is automatic without modes, and what is filled at once has nothing to close"
  );
  assert!(import.notes.iter().any(|note| {
    note.to_string()
      == "[wpn_pump] fire_modes: names more than one shot a pull, which its class never fires, so it is written as \
          single"
  }));

  assert!(
    firearms.ends_with("[weapon.wpn_bm16.sounds]\nreload = both\nreload_one = one\n"),
    "{firearms}"
  );

  let huds: String = text(&import, "weapons/huds.ltx");

  for part in [
    "[weapon_hud.wpn_pm_hud.motions]\nidle.motion = idle\nshot_aimed.motion = aimed\n",
    "[weapon_hud.wpn_pm_hud.empty_motions]\nidle.motion = idle_empty\n",
    "[weapon_hud.wpn_pm_hud.last_round_motions]\nshot.motion = last\nshot_aimed.motion = aimed\n",
    "[weapon_hud.wpn_bm16_hud.motions]\nidle.motion = idle\nshot.motion = shot_2\nreload.motion = \
     reload_2\nreload_one.motion = reload_1\n",
    "[weapon_hud.wpn_bm16_hud.empty_motions]\nidle.motion = idle_0\n",
    "[weapon_hud.wpn_bm16_hud.last_round_motions]\naim.motion = aim_1\nshot.motion = shot_1\n",
  ] {
    assert!(huds.contains(part), "{part}\n{huds}");
  }
}

const ATTACHMENTS: &str = "\
[wpn_ak74]
class = WP_AK74
scope_status = 2
scopes_sect = near, far
silencer_status = 2
silencer_name = wpn_addon_silencer
silencer_x = 227
silencer_y = 12
grenade_launcher_status = 0

[wpn_abakan]
class = WP_AK74
scope_status = 2
scopes_sect = far, near
silencer_status = 1
grenade_launcher_status = 0

[wpn_l85]
class = WP_LR300
modular_attachments = true
scope_status = 2
scopes_sect = near
silencer_status = 0
grenade_launcher_status = 0

[wpn_vintorez]
class = WP_LR300
modular_attachments = true
scope_status = 1
silencer_status = 1
grenade_launcher_status = 0

[wpn_groza]
class = WP_AK74
scope_status = 0
silencer_status = 2
silencer_name = wpn_addon_rifle
silencer_x = 227
silencer_y = 12
grenade_launcher_status = 0

[near]
scope_name = wpn_addon_scope
scope_x = 50
scope_y = -5

[far]
scope_name = wpn_addon_scope_x2.7
scope_x = 100
scope_y = -5

[wpn_addon_scope]
class = WP_SCOPE

[wpn_addon_scope_x2.7]
class = WP_SCOPE

[wpn_addon_silencer]
class = WP_SILEN
bullet_hit_power_k = 0.8
bullet_hit_impulse_k = 1
bullet_speed_k = 1.4
fire_dispersion_base_k = 1.25
cam_dispersion_k = 0.8

[wpn_addon_rifle]
class = WP_SILEN
";

#[test]
fn guns_that_take_the_same_attachments_share_a_slot_for_them() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", ATTACHMENTS).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let items: String = text(&import, "items/weapons.ltx");
  let find = |name: &str| -> Vec<&str> {
    items
      .split_once(&format!("[item.{name}]\n"))
      .expect("the item")
      .1
      .split("\n\n[item.")
      .next()
      .unwrap_or_default()
      .lines()
      .filter(|line| {
        [
          "equip_types",
          "slots",
          "mounts",
          "hidden_nodes",
          "[",
          "scope",
          "silencer",
          "1",
          "2",
        ]
        .iter()
        .any(|start| line.starts_with(start))
      })
      .collect()
  };

  assert_eq!(
    text(&import, "equipment/mounts.ltx"),
    "\
[equip_type.scope_x2_7]

[equip_type.scope]

[equip_type.silencer]

[equip_type.rifle_2]

[slot.scope_x2_7_mount]
order = 200
takes = scope_x2_7
worn_share = full

[slot.scope_mount]
order = 210
takes = scope
worn_share = full

[slot.silencer_mount]
order = 220
takes = silencer
worn_share = full

[slot.rifle_2_mount]
order = 230
takes = rifle_2
worn_share = full
",
    "two scopes in either order are one slot, and none has the name of what a creature's slots take"
  );
  assert_eq!(find("wpn_addon_scope"), ["equip_types = scope_x2_7, scope"]);
  assert_eq!(find("wpn_addon_scope_x2_7"), ["equip_types = scope_x2_7"]);
  assert_eq!(
    find("wpn_ak74"),
    [
      "slots.scope_x2_7_mount = 1",
      "mounts.1 = { slot = scope_x2_7_mount, shown_nodes = [wpn_scope], picture_x = 1, picture_y = -0.1 }",
      "slots.silencer_mount = 1",
      "mounts.2 = { slot = silencer_mount, shown_nodes = [wpn_silencer], picture_x = 4.54, picture_y = 0.24 }",
      "hidden_nodes = wpn_launcher, wpn_grenade_launcher",
    ]
  );
  assert_eq!(
    find("wpn_abakan"),
    [
      "slots.scope_x2_7_mount = 1",
      "mounts.1 = { slot = scope_x2_7_mount, shown_nodes = [wpn_scope], picture_x = 2, picture_y = -0.1 }",
      "hidden_nodes = wpn_launcher, wpn_grenade_launcher",
    ],
    "a built-in silencer is part of the gun"
  );
  assert_eq!(
    find("wpn_l85"),
    [
      "slots.scope_mount = 1",
      "mounts.1.slot = scope_mount",
      "mounts.1.shown_nodes = wpn_scoped_unhide",
      "mounts.1.hidden_nodes = wpn_scoped_hide",
      "mounts.1.picture_x = 1",
      "mounts.1.picture_y = -0.1",
      "hidden_nodes = wpn_scope, wpn_silencer, wpn_launcher, wpn_grenade_launcher",
    ]
  );
  assert_eq!(
    find("wpn_vintorez"),
    ["hidden_nodes = wpn_scope, wpn_launcher, wpn_grenade_launcher"],
    "a built-in scope that is a model of its own does not show the gun's"
  );
  assert_eq!(
    import
      .notes
      .iter()
      .filter(|note| note.message.contains("different places"))
      .map(|note| note.section.as_str())
      .collect::<Vec<&str>>(),
    ["wpn_ak74", "wpn_abakan"],
    "one place in the picture is kept of the two scopes'"
  );
}

#[test]
fn a_sight_magnifies_as_x_ray_s_view_narrows_and_a_scope_may_zoom_out() {
  let configs: &str = "\
[wpn_ak74]
class = WP_AK74
scope_status = 2
scopes_sect = place
zoom_enabled = true
scope_zoom_factor = 50

[place]
scope_name = wpn_addon_scope
scope_x = 0
scope_y = 0

[wpn_addon_scope]
class = WP_SCOPE
scope_zoom_factor = 25
scope_dynamic_zoom = on

[wpn_g36]
class = WP_AK74
scope_status = 1
zoom_enabled = true
scope_zoom_factor = 40

[wpn_blind]
class = WP_AK74
zoom_enabled = false

[wpn_vague]
class = WP_AK74
zoom_enabled = true
";
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", configs).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let firearms: String = text(&import, "weapons/firearms.ltx");
  let list = |name: &str| -> Vec<&str> {
    firearms
      .split(&format!("[weapon.{name}"))
      .skip(1)
      .flat_map(|part| part.split("\n\n").next().unwrap_or_default().lines())
      .filter(|line| line.contains("magnification"))
      .collect()
  };

  assert_eq!(
    text(&import, "weapons/attachments.ltx"),
    "[weapon_attachment.wpn_addon_scope.sight]\nmagnification = 4.05\nzoom.least_magnification = 1.78\n"
  );
  assert_eq!(list("wpn_ak74"), ["magnification = 1.97"]);
  assert_eq!(
    list("wpn_g36"),
    ["magnification = 2.49"],
    "a scope built in is the gun's own"
  );
  assert!(list("wpn_blind").is_empty(), "it takes no aim");
  assert!(list("wpn_vague").is_empty());
  assert_eq!(
    import
      .notes
      .iter()
      .filter(|note| note.key.as_deref() == Some("scope_zoom_factor"))
      .map(|note| note.section.as_str())
      .collect::<Vec<&str>>(),
    ["wpn_vague"]
  );
}

#[test]
fn a_silencer_multiplies_what_x_ray_does_and_a_gun_has_its_suppressed_effects() {
  let guns: &str = "\
[wpn_pb]
class = WP_PM
silencer_status = 1
snd_shoot = weapons\\shot
snd_silncer_shot = weapons\\quiet
flame_particles = weapons\\flame
silencer_smoke_particles = weapons\\quiet_smoke
light_disabled = true

[wpn_pm]
class = WP_PM
silencer_status = 2
silencer_name = wpn_addon_silencer
flame_particles = weapons\\flame
light_disabled = true

[wpn_fort]
class = WP_PM
silencer_status = 0
snd_silncer_shot = weapons\\quiet
flame_particles = weapons\\flame
light_disabled = true
";
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", &format!("{ATTACHMENTS}\n{guns}")).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let weapons: String = text(&import, "items/weapons.ltx");
  let silencer: &str = weapons
    .split_once("[item.wpn_addon_silencer]\n")
    .and_then(|(_, rest)| rest.split("\n\n[").next())
    .expect("the silencer");

  for (attribute, factor) in [
    ("weapon_hit_power", "0.8"),
    ("weapon_dispersion", "1.25"),
    ("weapon_recoil", "0.8"),
  ] {
    assert!(
      silencer.contains(&format!(
        "attribute = {attribute}, operation = multiply, magnitude = {factor}"
      )),
      "{silencer}"
    );
  }

  assert!(
    !silencer.contains("weapon_impulse") && !silencer.contains("weapon_bullet_speed"),
    "a factor of 1, or held to it, changes nothing: {silencer}"
  );
  assert_eq!(
    text(&import, "weapons/attachments.ltx"),
    "[weapon_attachment.wpn_addon_rifle]\nis_suppressing = true\n\n[weapon_attachment.wpn_addon_silencer]\nis_suppressing = true\n"
  );

  let firearms: String = text(&import, "weapons/firearms.ltx");
  let list = |name: &str| -> Vec<&str> {
    firearms
      .split(&format!("[weapon.{name}"))
      .skip(1)
      .flat_map(|part| part.split("\n\n").next().unwrap_or_default().lines())
      .filter(|line| line.contains("suppress") || line.contains(" = weapons"))
      .collect()
  };

  assert_eq!(
    list("wpn_pb"),
    [
      "is_suppressed = true",
      "flame = weapons\\flame",
      ".gun.suppressed_muzzle]",
      "smoke = weapons\\quiet_smoke",
      "shot = weapons.shot",
      "suppressed_shot = weapons.quiet",
    ]
  );
  assert_eq!(
    list("wpn_pm"),
    [
      "flame = weapons\\flame",
      ".gun.suppressed_muzzle]",
      "flame = weapons\\flame"
    ],
    "without a silenced sound X-Ray changes no effect either"
  );
  assert!(
    !list("wpn_fort").iter().any(|line| line.contains("suppress")),
    "no silencer fits it, so its silenced sound is never heard"
  );
}
