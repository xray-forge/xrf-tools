use std::sync::Arc;

use xrf_game_config::ConfigFile;
use xrf_ltx::{Ltx, LtxResolution};

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[boar_immunities]
burn_immunity = 1
shock_immunity = 1.0
chemical_burn_immunity = 1
radiation_immunity = 0
telepatic_immunity = 1
wound_immunity = 1
fire_wound_immunity = 0.50
strike_immunity = 1

[m_boar_damage]
default = 0.5, -1, 0.3
head = 1.5, 1, 0.3
neck = 1.5, -1, 0.3
tail = 0.5, -1, 0.3

[boar_protections]
skin_armor = 0.7
hit_fraction_monster = 0.4

[inventory]
max_weight = 40

[boar_leg]
class = II_ATTCH

[boar_template]
class = SM_BOARW
Spawn_Inventory_Item_Section = boar_leg
Spawn_Inventory_Item_Probability = 0.0
immunities_sect = boar_immunities
damage = m_boar_damage
health_hit_part = 0.5
power_hit_part = 0.5
bleeding_v = 0.04
wound_incarnation_v = 0
min_wound_size = 0.01
radiation_v = 0
radiation_health_v = 0
satiety_critical = 0.5
invulnerable_time = 1500
ph_box0_center = 0, 0.2, 0
ph_box0_size = 0.6, 0.4, 0.5
ph_mass = 250
ph_skel_fatal_impulse_factor = 12
SoundThreshold = 0.06
max_hear_dist = 60
DynamicHitCount = 8
critical_wound_threshold = 0.4
critical_wound_bones_head = head_bones
critical_wound_anim_head = critical_hit_head_0
critical_wound_bones_torso = torso_bones
critical_wound_anim_torso = critical_hit_torso_0
attack_params = boar_attacks
jump_delay = 2000
jump_factor = 1.8
jump_min_distance = 3
jump_max_distance = 6
jump_max_angle = 0.6
jump_hit_trace_range = 1.7
Accel_Calm = 2.5
Velocity_WalkFwdNormal = 1.75, 3.0, 3.0, 0.5, 1.0
Velocity_RunFwdNormal = 5.5, 2.0, 2.0, 0.5, 1.0

[head_bones]
Bip01_Head

[left_arm_bones]
bip01_l_forearm
Bip01_L_UpperArm
bip01_l_clavicle
bip01_l_poncho

[torso_bones]
bip01_spine
bip01_head

[boar_attacks]
stand_attack_0 = 0.5, 0.2, 100, 0, 0, 2, -0.7, 0.7, -5, 5, 1.5
stand_attack_1 = 0.5, 0.3
stand_attack_run_0 = 0, 1, 1800, 0, 1, 2, -1, 1, -1, 1, 3
jump_ataka_02 = 0, 0.4, 150, 1, 0, 0, -1, 1, -1, 1, 2

[boar_normal]:boar_template
protections_sect = boar_protections

[boar.strong]:boar_normal
immunities_sect = missing

[actor]
class = S_ACTOR
immunities_sect = boar_immunities
condition_sect = actor_condition
damage = lost_damage
ph_box0_center = 0, 0.9, 0
ph_box0_size = 0.35, 0.9, 0.35
ph_mass = 0

[actor_condition]
health_hit_part = 1
bleeding_v = 0
wound_incarnation_v = 0
min_wound_size = 0
radiation_v = 0
radiation_health_v = 0
satiety_health_v = 0.0001
satiety_critical = 0.3
limping_health_begin = 0.1
limping_health_end = 0.2

[lost]
class = SM_BOARW
Spawn_Inventory_Item_Section = boar_leg
Spawn_Inventory_Item_Probability = 0.3
immunities_sect = boar_immunities
condition_sect = lost_condition

[stalker]
class = AI_STL_S
inv_max_weight = 1000
sound_threshold = 0.08
sound_perceive_section = stalker_sounds
critical_wound_threshold = 1
critical_wound_decrease_quant = 0.5
body_parts_section_id = stalker_parts
movement_speeds = stalker_speeds

[stalker_parts]
head = head_bones
hand_left = left_arm_bones

[stalker_speeds]
free_stand_walk_forward = 1.1
free_stand_run_forward = 3.0

[stalker_sounds]
weapon = 2
npc = 0.5

[box]
class = O_INVBOX
immunities_sect = boar_immunities

[barman]
class = AI_TRD_S
visual = barman
";

#[test]
fn writes_what_creatures_share_once_and_names_it_for_most_of_them() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::of_resolution(
      "system.ltx",
      Arc::new(LtxResolution::new_plain(
        Ltx::read_from_str(SYSTEM)
          .and_then(Ltx::into_inherited)
          .expect("the config"),
      )),
    ),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let read = |path: &str| -> String {
    import
      .files
      .iter()
      .find(|file| file.path == path)
      .map(|file| file.text.replace("\r\n", "\n"))
      .expect("the file")
  };

  assert_eq!(
    read("creatures/creatures.ltx"),
    "\
[creature.boar_template]
type = monster
health = boar_template
body = boar
perception = boar
stagger = boar
attack = boar
locomotion = boar
immunities = boar_immunities

[creature.boar_normal]
type = monster
health = boar
body = boar
perception = boar
stagger = boar
attack = boar
locomotion = boar
immunities = boar_immunities

[creature.boar_strong]
type = monster
health = boar
body = boar
perception = boar
stagger = boar
attack = boar
locomotion = boar
immunities = missing

[creature.actor]
type = actor
health = lost
body = lost
immunities = boar_immunities

[creature.lost]
type = monster
perception = lost

[creature.stalker]
type = stalker
perception = stalker
stagger = stalker
locomotion = stalker
"
  );
  assert_eq!(
    read("creatures/loadouts.ltx"),
    "\
[loadout.lost]
items.boar_leg = { item = boar_leg, chance = 0.3 }
"
  );
  assert_eq!(
    read("entities/creatures.ltx"),
    "\
[entity.boar_template]
creature = boar_template
alife.schedule = creature

[entity.boar_normal]
creature = boar_normal
alife.schedule = creature

[entity.boar_strong]
creature = boar_strong
alife.schedule = creature

[entity.actor]
creature = actor
inventory = lost

[entity.lost]
creature = lost
inventory = lost_2
loadout = lost
alife.schedule = creature

[entity.stalker]
creature = stalker
inventory = stalker
alife.schedule = creature
"
  );
  assert_eq!(
    read("creatures/inventories.ltx"),
    "\
[creature_inventory.lost]
max_weight = 40
is_weight_limited = false
is_auto_wield = true

[creature_inventory.lost_2]
max_weight = 40

[creature_inventory.stalker]
max_weight = 1000
"
  );
  assert_eq!(
    read("creatures/immunities.ltx"),
    "\
[hit_immunities.boar_immunities.factors]
radiation = 0
bullet = 0.5

[hit_immunities.missing]
"
  );
  assert_eq!(
    read("creatures/health.ltx"),
    "\
[creature_health.boar_template.condition]
health_share = 0.5
bleeding_rate = 0.04
min_wound_size = 0.01
invulnerable_time = 1.5

[creature_health.boar_template.hit_scales]
default.hit = 0.5
default.wound = 0.3
groups.1 = { bones = [head, neck], hit = 1.5, wound = 0.3 }

[creature_health.boar_template.skin]
hit_fraction = 0.1

[creature_health.boar.condition]
health_share = 0.5
bleeding_rate = 0.04
min_wound_size = 0.01
invulnerable_time = 1.5

[creature_health.boar.hit_scales]
default.hit = 0.5
default.wound = 0.3
groups.1 = { bones = [head, neck], hit = 1.5, wound = 0.3 }

[creature_health.boar.skin]
armor = 0.7
hit_fraction = 0.4

[creature_health.lost.condition]
hunger.health_rate = 0.0001
hunger.critical = 0.3
limp.begin = 0.1
limp.end = 0.2
"
  );
  assert_eq!(
    read("creatures/bodies.ltx"),
    "\
[creature_body.boar]
height = 1
radius = 0.5
center_height = 0.2
mass = 250
killing_impulse_factor = 12
crash_damage_type = impact
injurious_crash_damage_type = radiation

[creature_body.lost]
height = 1.8
radius = 0.35
mass = 94
crash_damage_type = impact
injurious_crash_damage_type = radiation
"
  );
  assert_eq!(
    read("creatures/perception.ltx"),
    "\
[creature_perception.boar.memory]
hits = 8

[creature_perception.boar.hearing]
threshold = 0.06
max_distance = 60
is_shot_whole = true

[creature_perception.lost.hearing]
factors.weapon = 10

[creature_perception.stalker.hearing]
threshold = 0.08
factors.weapon = 2
factors.creature = 0.5
"
  );
  assert_eq!(
    read("creatures/staggers.ltx"),
    "\
[creature_stagger.boar]
threshold = 0.4

[creature_stagger.boar.parts]
1 = { bones = [bip01_head], motion = critical_hit_head_0 }
2 = { bones = [bip01_spine], motion = critical_hit_torso_0 }

[creature_stagger.stalker]
threshold = 1
recovery = 0.5

[creature_stagger.stalker.parts]
1 = { bones = [bip01_head], motion = norm_critical_hit_head_ }
2 = { zones = [left_arm], bones = [bip01_l_poncho], motion = norm_critical_hit_hend_left_ }
"
  );
  assert_eq!(
    read("creatures/attacks.ltx"),
    "\
[creature_attack.boar.strikes]
1.hit.damage_type = cut
1.hit.power = 0.2
1.hit.impulse = 100
1.hit.direction = 0, 0, 2
1.reach.distance = 1.5
1.reach.min_yaw = -0.7
1.reach.max_yaw = 0.7
2.is_running = true
2.hit.damage_type = cut
2.hit.power = 1
2.hit.impulse = 1800
2.hit.direction = 0, 1, 2
2.reach.distance = 3
2.reach.min_yaw = -1
2.reach.max_yaw = 1
2.reach.min_pitch = -1
2.reach.max_pitch = 1

[creature_attack.boar.jump]
delay = 2
speed_factor = 1.8
min_distance = 3
max_distance = 6
max_angle = 0.6
strike_distance = 1.7
hit.damage_type = cut
hit.power = 0.4
hit.impulse = 150
hit.direction = 1, 0, 0
"
  );
  assert_eq!(
    read("creatures/locomotion.ltx"),
    "\
[creature_locomotion.boar]
walk_speed = 1.75
run_speed = 5.5
acceleration = 2.5
turn_rate = 3

[creature_locomotion.stalker]
walk_speed = 1.1
run_speed = 3
turn_rate = 3.1415927
"
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[barman]: has X-Ray's trader class, so no creature is written; give it a stalker's class",
      "[boar_attacks] stand_attack_1: is not eleven numbers, so it is left out",
      "[actor_condition] power_hit_part: is missing, so it is written as 0.5",
      "[actor] damage: names [lost_damage], which is missing, so it is left out",
      "[actor] ph_mass: is no mass, so it is written as 94",
      "[lost] condition_sect: names [lost_condition], which is missing, so nothing harms it",
      "[boar_immunities] explosion_immunity: is missing, so it is written as 1",
      "[missing]: is missing, so creatures naming it take every hit whole",
      "[boar_template]: nothing is imported of satiety_critical (3 sections)",
    ]
  );
}
