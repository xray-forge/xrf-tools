//! Knives as weapons that strike.

use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[wpn_knife]
$spawn = weapons\\knife
class = WP_KNIFE
ammo_class = ammo_9x19_fmj
fire_distance = 1.8
hit_power = 1.0, 1.0, 0.9, 0.8
hit_power_2 = 1.5, 1.5, 1.5, 1.5
hit_impulse = 10
hit_impulse_2 = 50
hit_type = wound
hit_type_2 = wound_2
spash1_dist = 1.2
spash1_radius = 0.5
splash1_direction = 0, -0.3, 1
splash1_hits_count = 3
splash1_pervictim_hcount = 1
spash2_dist = 1
spash2_radius = 0.25
splash2_direction = 0, 0, 1
splash2_hits_count = 2
splash_hit_divide_factor = 0.75
hud = knife_hud
snd_draw = weapons\\draw
snd_shoot = weapons\\knife

[wpn_axe]
$spawn = weapons\\axe
class = W_KNIFE
fire_distance = 1.8
spash1_dist = 1
splash1_hits_count = 3
hit_power = 0.5f,
hit_type = unknown
hud = axe_hud

[knife_hud]
item_visual = weapons\\knife_hud
hands_position = 0, 0, 0
hands_orientation = 0, 0, 0
item_position = 0, 0, 0
item_orientation = 0, 0, 0
anm_show = knife_draw
anm_idle = knife_idle
anm_attack = knife_kick_1
anm_attack_e = knife_kick_end1
anm_attack2 = knife_kick_2
anm_attack2_e = knife_kick_end2

[axe_hud]
item_visual = weapons\\axe_hud
hands_position = 0, 0, 0
hands_orientation = 0, 0, 0
item_position = 0, 0, 0
item_orientation = 0, 0, 0
anm_attack = axe_blow, , -1, 0.2s
anm_attack_end = axe_end
anm_attack_e = axe_unused
";

/// A knife whose sphere lacks what X-Ray requires of it, and which strikes more than a definition holds, beside an
/// item with the name of its second strike.
const LACKING: &str = "\
[wpn_knife]
class = WP_KNIFE
hit_power = 1
hit_power_2 = 1
hit_impulse = 0
hit_impulse_2 = 0
hit_type = wound
hit_type_2 = wound
spash1_dist = 1
spash1_radius = 0.5
splash1_direction = 0, 0, 0
splash1_hits_count = 300
splash1_pervictim_hcount = 1
spash2_dist = 1
spash2_radius = 0.5
hud = knife_hud

[wpn_knife_stab]
class = WP_KNIFE
hit_power = 1
hit_impulse = 0
hit_type = wound
fire_distance = 1
hud = knife_hud

[knife_hud]
item_visual = weapons\\knife_hud
";

fn import() -> XrayDefinitionImport {
  import_config(SYSTEM)
}

fn import_config(system: &str) -> XrayDefinitionImport {
  XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", system).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported")
}

fn text(import: &XrayDefinitionImport, path: &str) -> String {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the file")
}

#[test]
fn a_knife_slashes_what_its_sphere_holds_and_stabs_one_with_all_its_hits() {
  let import: XrayDefinitionImport = import();

  assert_eq!(
    text(&import, "weapons/melee.ltx"),
    "\
[weapon.wpn_knife]
hud = knife_hud
secondary = wpn_knife_stab

[weapon.wpn_knife.strike]
hit.damage_type = cut
hit.power = 1
hit.impulse = 10
hit.direction = 0, 0, 1
reach.distance = 1.7
reach.min_yaw = -0.45
reach.max_yaw = 0.45
reach.min_pitch = -0.721
reach.max_pitch = 0.138
max_targets = 3
next_target_share = 0.75

[weapon.wpn_knife.sounds]
draw = weapons.draw
strike = weapons.knife

[weapon.wpn_knife_stab.strike]
hit.damage_type = cut
hit.power = 3
hit.impulse = 100
hit.direction = 0, 0, 1
reach.distance = 1.25
reach.min_yaw = -0.253
reach.max_yaw = 0.253
reach.min_pitch = -0.253
reach.max_pitch = 0.253

[weapon.wpn_knife_stab.sounds]
strike = weapons.knife

[weapon.wpn_axe]
hud = axe_hud

[weapon.wpn_axe.strike]
hit.damage_type = cut
hit.power = 0.5
hit.impulse = 0
hit.direction = 0, 0, 1
reach.distance = 1.8
reach.min_yaw = -0.1
reach.max_yaw = 0.1
reach.min_pitch = -0.1
reach.max_pitch = 0.1
"
  );
  assert!(text(&import, "entities/items.ltx").contains("weapon = wpn_knife"));

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for note in [
    "[wpn_knife] hit_power: differs by difficulty, and the hardest one's 1 is written for all",
    "[wpn_axe] hit_power: '0.5f' is no number, and is imported as 0.5, which X-Ray reads of it",
    "[axe_hud] anm_attack: has a `speed` of -1, below 0, so it is written as 1",
    "[axe_hud] anm_attack: '0.2s' is no number, and is imported as 0.2, which X-Ray reads of it",
    "[wpn_axe] hit_type: names no hit type, so it is written as cut",
    "[wpn_axe] hit_impulse: is missing, so it pushes nobody",
    "[wpn_axe] spash1_radius: is missing, so the strike reaches straight ahead over the `fire_distance`",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }

  assert!(!notes.iter().any(|note| note.contains("item alone")), "{notes:#?}");
}

#[test]
fn a_knife_that_lacks_a_part_of_its_sphere_strikes_with_what_the_notes_say() {
  let import: XrayDefinitionImport = import_config(LACKING);
  let melee: String = text(&import, "weapons/melee.ltx");
  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  assert!(melee.contains("max_targets = 255\n"), "{melee}");

  for note in [
    "[wpn_knife] splash1_hits_count: strikes 300 at once, and 255 are written",
    "[wpn_knife] splash1_direction: gives no direction, so the strike reaches straight ahead",
    "[wpn_knife] splash2_direction: gives no direction, so the strike reaches straight ahead",
    "[wpn_knife] splash2_hits_count: is missing, so it is read as 1",
    "[wpn_knife] splash_hit_divide_factor: is missing, so it is read as 1",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }
}

#[test]
fn a_knifes_second_strike_takes_no_name_of_an_item() {
  let import: XrayDefinitionImport = import_config(LACKING);
  let melee: String = text(&import, "weapons/melee.ltx");

  assert!(melee.contains("secondary = wpn_knife_stab_2\n"), "{melee}");
  assert_eq!(
    melee.matches("[weapon.wpn_knife_stab_2.strike]\n").count(),
    1,
    "{melee}"
  );
  assert_eq!(melee.matches("[weapon.wpn_knife_stab.strike]\n").count(), 1, "{melee}");
}

#[test]
fn a_knifes_hud_has_the_motions_of_both_strikes_and_of_the_knife_drawn_back() {
  let huds: String = text(&import(), "weapons/huds.ltx");
  let motions = |hud: &str| -> Vec<String> {
    huds
      .split(&format!("[weapon_hud.{hud}.motions]\n"))
      .nth(1)
      .expect("the motions")
      .lines()
      .take_while(|line| !line.is_empty())
      .map(String::from)
      .collect()
  };

  assert_eq!(
    motions("knife_hud"),
    [
      "draw.motion = knife_draw",
      "idle.motion = knife_idle",
      "strike.motion = knife_kick_1",
      "strike_end.motion = knife_kick_end1",
      "secondary_strike.motion = knife_kick_2",
      "secondary_strike_end.motion = knife_kick_end2",
    ]
  );
  assert_eq!(
    motions("axe_hud"),
    [
      "strike.motion = axe_blow",
      "strike.early_end = 0.2",
      "strike_end.motion = axe_end",
    ],
    "the key that X-Ray plays comes first"
  );
}
