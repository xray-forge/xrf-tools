//! Grenades and bolts as weapons that are thrown from the hand.

use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[grenade.f1]
$spawn = weapons\\f1
class = G_F1_S
destroy_time = 2500
force_min = 10
force_const = 25
force_max = 30
force_grow_speed = 20
hud = grenade_hud
snd_checkout = weapons\\checkout, 1.0, 0.4

[bolt]
$spawn = weapons\\bolt
class = II_BOLT
destroy_time = 10000
force_min = 10
force_const = 20
force_max = 10
hud = grenade_hud
hud_fov = 0.5

[grenade_unheld]
$spawn = weapons\\unheld
class = G_F1_S
destroy_time = 2500
force_const = 25

[grenade_weak]
$spawn = weapons\\weak
class = G_F1_S
destroy_time = 2500
hud = grenade_hud

[grenade_hud]
item_visual = weapons\\grenade_hud
hands_position = 0, 0, 0
hands_orientation = 0, 0, 0
item_position = 0, 0, 0
item_orientation = 0, 0, 0
anm_show = f1_draw
anm_hide = f1_holster
anm_idle = f1_idle
anm_throw_begin = f1_throw_begin
anm_throw_idle = f1_throw_idle
anm_throw = f1_throw
";

fn import() -> XrayDefinitionImport {
  XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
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
fn a_grenade_is_charged_by_the_time_its_speed_takes_to_grow_and_a_bolt_never_runs_out() {
  let import: XrayDefinitionImport = import();

  assert_eq!(
    text(&import, "weapons/throwables.ltx"),
    "\
[weapon.grenade_f1]
hud = grenade_hud

[weapon.grenade_f1.throw]
speed = 25

[weapon.grenade_f1.throw.charge]
start_speed = 10
full_speed = 30
time = 1

[weapon.grenade_f1.sounds]
throw_start = weapons.checkout

[weapon.bolt]
hud = grenade_hud
hud_field_of_view = 41.5

[weapon.bolt.throw]
speed = 20
is_unlimited = true
"
  );
  assert_eq!(
    text(&import, "weapons/huds.ltx"),
    "\
[weapon_hud.grenade_hud]
visual = weapons\\grenade_hud

[weapon_hud.grenade_hud.motions]
draw.motion = f1_draw
holster.motion = f1_holster
idle.motion = f1_idle
throw_start.motion = f1_throw_begin
throw_hold.motion = f1_throw_idle
throw.motion = f1_throw
"
  );
  assert_eq!(import.issues.iter().count(), 0, "{:?}", import.issues);
}

#[test]
fn notes_what_nobody_holds_or_throws_and_a_throw_that_gains_no_speed() {
  let notes: Vec<String> = import()
    .notes
    .iter()
    .map(ToString::to_string)
    .filter(|note| note.contains("hud:") || note.contains("force_"))
    .collect();

  assert_eq!(
    notes,
    [
      "[bolt] force_grow_speed: makes no speed grow from `force_min` to `force_max`, so the throw is not held back",
      "[grenade_unheld] hud: names no hud section, so nobody holds it",
      "[grenade_weak] force_const: is no speed, so nobody throws it",
    ]
  );
}
