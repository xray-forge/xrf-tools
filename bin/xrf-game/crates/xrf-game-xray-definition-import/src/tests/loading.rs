//! Loading of imported definitions as the game does it.

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_ballistics::{ExplosionBlast, ExplosionDefinition, ExplosionFragments};
use xrf_game_behaviour::{
  CreatureAttackDefinition, CreatureHearing, CreaturePerceptionDefinition, CreatureStaggerDefinition, MemoryCapacity,
  MonsterJump, MonsterStrike, SoundFactors, StaggerPart,
};
use xrf_game_collision::CreatureShape;
use xrf_game_config::ConfigFile;
use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_contract::{StrikeHit, StrikeReach};
use xrf_game_definition::{DefinitionLoader, DefinitionReference, DefinitionValue};
use xrf_game_health::{
  ArmorDefinition, BoneHitScale, CreatureCondition, CreatureHunger, CreatureLimp, DamageRule, DamageRules,
  DefinedCreature, SkinArmor,
};
use xrf_game_inventory::{ItemDefinition, ItemMount, ItemUses};
use xrf_game_navigation::LocomotionSettings;
use xrf_game_objects::EntityName;
use xrf_game_state::{GameCreatures, GameDefinitions};
use xrf_game_weapons::WeaponDefinition;
use xrf_math::glam::Vec3;
use xrf_sound_definition::SoundDefinitions;

use crate::damage::hit_type::HitType;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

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

fn read(files: Vec<DefinitionSource>, system: Option<&ConfigFile>) -> (GameDefinitions, Vec<String>) {
  let (sounds, files): (Vec<DefinitionSource>, Vec<DefinitionSource>) =
    files.into_iter().partition(|file| file.path.starts_with("sounds/"));
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let sounds: SoundDefinitions = SoundDefinitions::read(&[DefinitionLayer { files: sounds }], &mut issues);
  let mut loader: DefinitionLoader = DefinitionLoader::new(GameDefinitions::list_kinds(), &[DefinitionLayer { files }])
    .with_others(sounds.get_names().clone());
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

  issues.append(loader.finish());

  (definitions, issues.iter().map(ToString::to_string).collect())
}

fn import(system: &str) -> (XrayDefinitionImport, GameDefinitions, Vec<String>) {
  let config: ConfigFile = ConfigFile::parse("system.ltx", system).expect("the configs");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&config, &XrayConfigFiles::default(), None).expect("imported");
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
      .get(&EntityName::new(name))
      .and_then(|item| item.usage.clone())
      .expect("a use")
  };
  let find = |name: &str| definitions.effects.find(name).expect("an effect");

  assert!(import.notes.is_empty() && issues.is_empty(), "{issues:?}");
  // One immediate effect, and one for each of X-Ray's 17 boosters.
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

#[test]
fn every_hit_type_of_xray_has_an_imported_damage_type_that_its_boosters_change() {
  let definitions: GameDefinitions = import("").1;
  let rules: DamageRules = definitions.damage_types.get_rules(&definitions.attributes);

  for name in [
    "burn",
    "light_burn",
    "shock",
    "chemical_burn",
    "radiation",
    "telepatic",
    "wound",
    "wound_2",
    "fire_wound",
    "strike",
    "explosion",
  ] {
    let hit_type: HitType = HitType::find(name).expect("a hit type");
    let rule: Option<&DamageRule> = rules.find(hit_type.damage_type);

    assert!(
      rule.is_some_and(|rule| rule.immunities.len() == 1 && rule.protections.len() == 1),
      "{name} has a damage type with an immunity and a protection"
    );
  }
}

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
hit_power = 0.4, 0.4, 0.4, 0.4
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
hud = WPN_Spas12_HUD
hud_fov_addition_modifier = 0.05
motion_mark_reload = filled
bullet_bones = shell
zoom_enabled = false
zoom_rotate_time = 0.5
flame_particles = flame
smoke_particles = smoke
light_color = 0.6, 0.5, 0.3
light_range = 5
light_var_color = 0.05
light_var_range = 0.5
light_time = 0.2
snd_draw = draw, 0.5
snd_holster = holster, 0.5
snd_shoot = shoot, 0.5
snd_shot_misfire = shot_misfire, 0.5
snd_empty = empty, 0.5
snd_misfire = misfire, 0.5
snd_reload = reload, 0.5
snd_reload_empty = reload_empty, 0.5
snd_reload_misfire = reload_misfire, 0.5
snd_reload_1 = reload_1, 0.5
snd_switch_mode = switch_mode, 0.5
snd_open_weapon = open_weapon, 0.5
snd_add_cartridge = add_cartridge, 0.5
snd_close_weapon = close_weapon, 0.5
snd_close_weapon_empty = close_weapon_empty, 0.5
snd_draw_actor = draw_actor, 0.5
snd_holster_actor = holster_actor, 0.5
snd_shoot_actor_first = shoot_actor_first, 0.5
snd_shoot_actor = shoot_actor, 0.5
snd_shot_misfire_actor = shot_misfire_actor, 0.5
snd_empty_actor = empty_actor, 0.5
snd_misfire_actor = misfire_actor, 0.5
snd_reload_actor = reload_actor, 0.5
snd_reload_empty_actor = reload_empty_actor, 0.5
snd_reload_misfire_actor = reload_misfire_actor, 0.5
scope_status = 2
scope_name = wpn_addon_scope_x2.7
scope_x = 47
scope_y = -1
silencer_status = 1
grenade_launcher_status = 0

[wpn_spas12_hud]
item_visual = hud.ogf
rpm_anim_fix = false
hands_position = 1, 2, 3
hands_orientation = 4, 5, 6
item_position = 1, 1, 1
item_orientation = 2, 2, 2
attach_place_idx = 1
base_hud_offset_pos = 3, 3, 3
base_hud_offset_rot = 4, 4, 4
aim_hud_offset_pos = 5, 5, 5
aim_hud_offset_rot = 6, 6, 6
fire_bone = muzzle
fire_point = 7, 7, 7
anm_show = hands_show, item, 2, 0.1
anm_show_empty = hands_show_empty, item, 2, 0.1
anm_hide = hands_hide, item, 2, 0.1
anm_hide_empty = hands_hide_empty, item, 2, 0.1
anm_idle = hands_idle, item, 2, 0.1
anm_idle_empty = hands_idle_empty, item, 2, 0.1
anm_idle_aim = hands_idle_aim, item, 2, 0.1
anm_idle_aim_empty = hands_idle_aim_empty, item, 2, 0.1
anm_idle_aim_start = hands_idle_aim_start, item, 2, 0.1
anm_idle_aim_start_empty = hands_idle_aim_start_empty, item, 2, 0.1
anm_idle_aim_end = hands_idle_aim_end, item, 2, 0.1
anm_idle_aim_end_empty = hands_idle_aim_end_empty, item, 2, 0.1
anm_shots = hands_shots, item, 2, 0.1
anm_shots_aim = hands_shots_aim, item, 2, 0.1
anm_shot_l = hands_shot_l, item, 2, 0.1
anm_shots_aim_l = hands_shots_aim_l, item, 2, 0.1
anm_reload = hands_reload, item, 2, 0.1
anm_reload_empty = hands_reload_empty, item, 2, 0.1
anm_reload_misfire = hands_reload_misfire, item, 2, 0.1
anm_switch_mode = hands_switch_mode, item, 2, 0.1
anm_switch_mode_empty = hands_switch_mode_empty, item, 2, 0.1
anm_open = hands_open, item, 2, 0.1
anm_add_cartridge = hands_add_cartridge, item, 2, 0.1
anm_close = hands_close, item, 2, 0.1
anm_close_empty = hands_close_empty, item, 2, 0.1

[wpn_addon_scope_x2.7]
class = WP_SCOPE
scope_zoom_factor = 40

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
  let shotgun: &WeaponDefinition = &definitions
    .weapons
    .get(&EntityName::new("wpn_spas12"))
    .expect("read")
    .definition;

  assert!(
    import.notes.is_empty() && issues.is_empty(),
    "{:?} {issues:?}",
    import.notes
  );
  assert_eq!(shotgun.sounds.player.reload_jammed, sound("reload_misfire_actor"));
  // Every value differs from its default, so a misspelled field of the import shows as a warning above.
  assert_eq!(shotgun.gun.as_ref().map(|gun| gun.recoil.relax_speed), Some(5.0));
  assert_eq!(
    shotgun.gun.as_ref().and_then(|gun| gun.aim_recoil.step_horizontal),
    Some(1.0)
  );
  assert_eq!(
    definitions
      .weapons
      .get_ammo()
      .get(&EntityName::new("ammo_12_70_buck"))
      .map(|it| it.pellets),
    Some(9)
  );
  assert_eq!(
    definitions.items.get_ammo_classes(&EntityName::new("wpn_spas12")),
    [EntityName::of_section("ammo_12.70_buck")],
    "supplies bring its ammo"
  );

  let item: &ItemDefinition = definitions
    .items
    .get(&EntityName::new("wpn_spas12"))
    .expect("the shotgun");
  let mount: &ItemMount = &item.mounts[0];

  assert_eq!(item.slots.get("scope_x2_7_mount"), Some(&1));
  assert_eq!((mount.slot.get_name(), item.mounts.len()), ("scope_x2_7_mount", 1));
  assert_eq!(mount.shown_nodes, ["wpn_scoped_unhide"]);
  assert_eq!(mount.hidden_nodes, ["wpn_scoped_hide"]);
  assert_eq!((mount.picture_x, mount.picture_y), (0.94, -0.02));
  assert_eq!(
    item.hidden_nodes,
    ["wpn_scope", "wpn_launcher", "wpn_grenade_launcher"],
    "the scope is a model of its own, a launcher does not fit, and the silencer is built in"
  );
}

const GRENADE: &str = "\
[grenade.f1]
$spawn = weapons\\f1
class = G_F1_S
inv_weight = 0.6
cost = 100
blast = 3
blast_r = 6
blast_impulse = 150
up_throw_factor = 1.2
hit_type_blast = explosion
frags = 12
frags_r = 20
frag_hit = 0.3
frag_hit_impulse = 100
fragment_speed = 50
hit_type_frag = fire_wound
";

#[test]
fn reads_every_field_of_an_explosion_an_import_writes() {
  let (import, definitions, issues) = import(GRENADE);

  assert!(issues.is_empty(), "{:?} {issues:?}", import.notes);
  assert_eq!(
    definitions.explosions.get(&EntityName::of_section("grenade.f1")),
    Some(&ExplosionDefinition {
      particles: None,
      sound: None,
      light: None,
      blast: Some(ExplosionBlast {
        radius: 6.0,
        power: 3.0,
        impulse: 150.0,
        up_throw: 1.2,
        damage_type: DefinitionReference::parse("explosion").expect("a name"),
      }),
      fragments: Some(ExplosionFragments {
        count: 12,
        speed: 50.0,
        range: 20.0,
        power: 0.3,
        impulse: 100.0,
        armor_piercing: 1.0,
        damage_type: DefinitionReference::parse("bullet").expect("a name"),
      }),
    })
  );
}

const ARMORS: &str = "\
[stalker_outfit]
class = E_STLK
slot = 6
immunities_sect = outfit_immunities
bones_koeff_protection = outfit_bones
hit_fraction_actor = 0.75
fire_wound_param_1 = 0.5
fire_wound_param_2 = 0.6
burn_protection = 0.1
shock_protection = 0.1
chemical_burn_protection = 0.1
radiation_protection = 0.1
telepatic_protection = 0.1
wound_protection = 0.1
strike_protection = 0.1
explosion_protection = 0.1

[outfit_immunities]
burn_immunity = 0.2
shock_immunity = 0.2
chemical_burn_immunity = 0.2
radiation_immunity = 0.2
telepatic_immunity = 0.2
wound_immunity = 0.2
fire_wound_immunity = 0.2
strike_immunity = 0.2
explosion_immunity = 0.2

[outfit_bones]
ap_scale = 0.8
default = 1, 0.1
bip01_spine = 1, 0.5
bip01_head = 1, -1
";

#[test]
fn reads_every_field_of_armour_an_import_writes() {
  let (import, definitions, issues) = import(ARMORS);
  let armor: &ArmorDefinition = definitions
    .armors
    .get(&EntityName::new("stalker_outfit"))
    .expect("read");

  assert!(
    import.notes.is_empty() && issues.is_empty(),
    "{:?} {issues:?}",
    import.notes
  );
  assert_eq!(armor.protection.iter().filter(|(_, taken)| **taken == 0.1).count(), 8);
  assert_eq!(armor.wear.iter().filter(|(_, worn)| **worn == 0.2).count(), 9);
  assert_eq!(armor.bullets.piercing_scale, 0.8);
  assert_eq!(armor.bullets.piercing_bands.map(|bands| bands.margin), Some(0.6));
  assert_eq!(
    [Some("bip01_spine"), Some("bip01_head"), None].map(|bone| armor.bullets.get_armor(bone)),
    [0.5, 0.0, 0.1]
  );
}

const CREATURE_PARTS: &str = "\
[immunities]
burn_immunity = 0.2
shock_immunity = 0.2
chemical_burn_immunity = 0.2
radiation_immunity = 0.2
telepatic_immunity = 0.2
wound_immunity = 0.2
fire_wound_immunity = 0.2
strike_immunity = 0.2
explosion_immunity = 0.2

[actor_damage]
default = 0.5, -1, 0.25
bip01_head = 4, -1, 2

[hide]
skin_armor = 0.5
hit_fraction_monster = 0.3
";

const CREATURE_KEYS: &str = "\
immunities_sect = Immunities
damage = actor_damage
health_hit_part = 0.1
power_hit_part = 0.2
killing_hit_treshold = 0.3
last_chance_health = 0.4
invulnerable_time = 500
bleeding_v = 0.6
bleed_speed_k = 0.7
wound_incarnation_v = 0.8
min_wound_size = 0.9
health_restore_v = 1.1
radiation_v = 1.2
radiation_health_v = 1.3
satiety_health_v = 0.14
satiety_critical = 0.15
limping_health_begin = 0.16
limping_health_end = 0.17
";

#[test]
fn reads_every_field_of_creatures_an_import_writes() {
  let (import, definitions, issues) = import(&format!(
    "{CREATURE_PARTS}\n[actor]\nclass = S_ACTOR\n{CREATURE_KEYS}\n[boar.strong]\nclass = SM_BOARW\nprotections_sect = \
     hide\n{CREATURE_KEYS}"
  ));
  let actor: &DefinedCreature = definitions
    .creatures
    .healths
    .get(&EntityName::new("actor"))
    .expect("read");
  let boar: &DefinedCreature = definitions
    .creatures
    .healths
    .get(&EntityName::of_section("boar.strong"))
    .expect("read by its section");
  let condition: CreatureCondition = CreatureCondition {
    health_share: 0.1,
    stamina_share: 0.2,
    killing_hit_threshold: 0.3,
    last_chance_health: 0.4,
    invulnerable_time: 0.5,
    bleeding_rate: 0.6,
    bleeding_factor: 0.7,
    wound_healing_rate: 0.8,
    min_wound_size: 0.9,
    health_restore_rate: 1.1,
    radiation_rate: 1.2,
    radiation_health_rate: 1.3,
    hunger: None,
    limp: None,
  };

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[boar.strong]: nothing is imported of satiety_health_v, satiety_critical, limping_health_begin, \
       limping_health_end"
    ]
  );
  assert_eq!(boar.health.condition, condition);
  assert_eq!(
    boar.health.skin,
    Some(SkinArmor {
      armor: 0.5,
      hit_fraction: 0.3
    })
  );
  assert_eq!(
    actor.health.condition,
    CreatureCondition {
      hunger: Some(CreatureHunger {
        health_rate: 0.14,
        critical: 0.15
      }),
      limp: Some(CreatureLimp { begin: 0.16, end: 0.17 }),
      ..condition
    }
  );
  assert_eq!(actor.health.skin, None);
  assert_eq!(
    actor
      .immunities
      .factors
      .iter()
      .filter(|(_, factor)| **factor == 0.2)
      .count(),
    9
  );
  assert_eq!(
    [Some("bip01_head"), None].map(|bone| actor.health.hit_scales.get(bone)),
    [
      BoneHitScale { hit: 4.0, wound: 2.0 },
      BoneHitScale { hit: 0.5, wound: 0.25 }
    ]
  );
}

#[test]
fn reads_every_field_of_bodies_and_perception_an_import_writes() {
  let (import, definitions, issues) = import(
    "[boar]\nclass = SM_BOARW\nph_box0_center = 0, 0.2, 0\nph_box0_size = 0.5, 0.6, 0.55\nph_mass = 250\n\
     knockdown_speed = 2\nph_skel_fatal_impulse_factor = 12\nSoundThreshold = 0.06\nmax_hear_dist = 60\n\
     DynamicHitCount = 8\nDynamicSoundsCount = 16\n\
     [stalker]\nclass = AI_STL_S\nsound_threshold = 0.08\nweapon = 2\nitem = 3\nnpc = 4\nworld = 5\n",
  );
  let body: &CreatureShape = definitions
    .creatures
    .shapes
    .find(&EntityName::new("boar"))
    .expect("a body");
  let perceive = |section: &str| -> CreaturePerceptionDefinition {
    definitions
      .creatures
      .perceptions
      .get(&EntityName::new(section))
      .map(|perception| CreaturePerceptionDefinition::clone(perception))
      .expect("a perception")
  };

  assert!(
    import.notes.is_empty() && issues.is_empty(),
    "{:?} {issues:?}",
    import.notes
  );
  assert_eq!(
    [
      body.height,
      body.radius,
      body.mass,
      body.knockdown_speed,
      body.fatal_factor
    ],
    [1.2, 0.5, 250.0, 2.0, 12.0]
  );
  assert!(definitions.creatures.shapes.find(&EntityName::new("stalker")).is_none());
  assert_eq!(
    perceive("boar"),
    CreaturePerceptionDefinition {
      memory: MemoryCapacity { hits: 8, sounds: 16 },
      hearing: CreatureHearing {
        threshold: 0.06,
        max_distance: Some(60.0),
        is_shot_whole: true,
        factors: SoundFactors::default(),
      },
    }
  );
  assert_eq!(
    perceive("stalker"),
    CreaturePerceptionDefinition {
      memory: MemoryCapacity::default(),
      hearing: CreatureHearing {
        threshold: 0.08,
        factors: SoundFactors {
          weapon: 2.0,
          item: 3.0,
          creature: 4.0,
          world: 5.0,
        },
        ..CreatureHearing::default()
      },
    }
  );
}

#[test]
fn reads_every_field_of_staggers_attacks_and_locomotion_an_import_writes() {
  let (import, definitions, issues) = import(
    "[dog]\nclass = SM_DOG_S\nph_box0_center = 0, 0.2, 0\nph_box0_size = 0.3, 0.4, 0.5\n\
     critical_wound_threshold = 0.3\ncritical_wound_decrease_quant = 0.1\ncritical_wound_bones_head = head\n\
     critical_wound_anim_head = critical_hit_head_0\nattack_params = attacks\njump_delay = 3000\njump_factor = 1.7\n\
     jump_min_distance = 4\njump_max_distance = 7\njump_max_angle = 0.5\njump_max_height = 2.5\n\
     jump_hit_trace_range = 2\nAccel_Calm = 2.5\nVelocity_WalkFwdNormal = 1.45, 3.5, 2.5\n\
     Velocity_RunFwdNormal = 6.5, 4\n\
     [head]\nbip01_head\n\
     [attacks]\nstand_attack_run_0 = 0.5, 0.2, 100, 1, 2, 3, -0.7, 0.6, -0.5, 0.4, 1.5\n\
     jump_ataka_02 = 0, 0.4, 150, 0, 1, 4, -1, 1, -1, 1, 2\n",
  );
  let creatures: &GameCreatures = &definitions.creatures;

  assert!(
    import.notes.is_empty() && issues.is_empty(),
    "{:?} {issues:?}",
    import.notes
  );
  assert_eq!(
    *creatures.staggers[&EntityName::new("dog")],
    CreatureStaggerDefinition {
      threshold: 0.3,
      recovery: 0.1,
      parts: vec![StaggerPart {
        zones: Vec::new(),
        bones: vec![String::from("bip01_head")],
        motion: String::from("critical_hit_head_0"),
      }],
    }
  );
  assert_eq!(
    *creatures.attacks[&EntityName::new("dog")],
    CreatureAttackDefinition {
      strikes: vec![MonsterStrike {
        is_running: true,
        hit: StrikeHit {
          damage_type: DefinitionReference::parse("cut").expect("a name"),
          power: 0.2,
          impulse: 100.0,
          direction: Vec3::new(1.0, 2.0, 3.0),
        },
        reach: StrikeReach {
          distance: 1.5,
          min_yaw: Some(-0.7),
          max_yaw: Some(0.6),
          min_pitch: Some(-0.5),
          max_pitch: Some(0.4),
        },
      }],
      jump: Some(MonsterJump {
        delay: 3.0,
        speed_factor: 1.7,
        min_distance: 4.0,
        max_distance: 7.0,
        max_angle: 0.5,
        max_height: Some(2.5),
        strike_distance: 2.0,
        hit: StrikeHit {
          damage_type: DefinitionReference::parse("cut").expect("a name"),
          power: 0.4,
          impulse: 150.0,
          direction: Vec3::new(0.0, 1.0, 4.0),
        },
      }),
    }
  );
  assert_eq!(
    creatures.locomotions[&EntityName::new("dog")],
    LocomotionSettings {
      max_walk_speed: 1.45,
      max_run_speed: 6.5,
      acceleration: 2.5,
      rotation_rate: 3.5,
      radius: 0.3,
    }
  );
}
