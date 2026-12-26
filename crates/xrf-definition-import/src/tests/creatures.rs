use xrf_ltx::Ltx;

use crate::import::definition_import::DefinitionImport;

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

[boar_template]
class = SM_BOARW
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
immunities_sect = boar_immunities
condition_sect = lost_condition

[stalker]
class = AI_STL_S
sound_threshold = 0.08
sound_perceive_section = stalker_sounds

[stalker_sounds]
weapon = 2
npc = 0.5

[box]
class = O_INVBOX
immunities_sect = boar_immunities
";

#[test]
fn writes_what_creatures_share_once_and_names_it_for_most_of_them() {
  let import: DefinitionImport = DefinitionImport::read(
    &Ltx::read_from_str(SYSTEM)
      .and_then(Ltx::into_inherited)
      .expect("the config"),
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
health = boar_template
immunities = boar_immunities
body = boar
perception = boar

[creature.boar_normal]
health = boar
immunities = boar_immunities
body = boar
perception = boar

[creature.boar_strong]
health = boar
immunities = missing
body = boar
perception = boar

[creature.actor]
health = lost
immunities = boar_immunities
body = lost

[creature.lost]
perception = lost

[creature.stalker]
perception = stalker
"
  );
  assert_eq!(
    read("creatures/immunities.ltx"),
    "\
[hit_immunities.boar_immunities]
radiation = 0
fire_wound = 0.5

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
zones.1.bones = head, neck
zones.1.hit = 1.5
zones.1.wound = 0.3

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
zones.1.bones = head, neck
zones.1.hit = 1.5
zones.1.wound = 0.3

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

[creature_body.lost]
height = 1.8
radius = 0.35
mass = 94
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
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[actor_condition] power_hit_part: is missing, so it is written as 0.5",
      "[actor] damage: names [lost_damage], which is missing, so it is left out",
      "[actor] ph_mass: is no mass, so it is written as 94",
      "[lost] condition_sect: names [lost_condition], which is missing, so nothing harms it",
      "[boar_immunities] explosion_immunity: is missing, so it is written as 1",
      "[missing]: is missing, so creatures naming it take every hit whole",
    ]
  );
}
