//! The firearms a new game reads, timed by the motions of the hands `[actor_hud_05]` names: left untimed, as though the
//! hands played nothing, where the section, its model or the model's skeleton is missing.

use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_config::ConfigSource;
use xrf_game_weapons::{HandsMotions, WeaponConfigs, WeaponHudConfig};

use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;

/// A rifle whose hud names the hands' draw and idle motions.
const RIFLE: &str = "\
[wpn_ak74]
class = WP_AK74
hud = wpn_ak74_hud
rpm = 600

[wpn_ak74_hud]
item_visual = weapons\\wpn_ak74_hud.ogf
anm_draw = hand_draw, wpn_draw
anm_idle = hand_idle, wpn_idle
";

/// The configs whose `system.ltx` holds `text`.
fn configs(text: &str) -> TextConfigSource {
  TextConfigSource::new(text, &[])
}

/// The rifle's hud as it reads with the hands playing nothing.
fn untimed_hud(configs: &TextConfigSource) -> WeaponHudConfig {
  WeaponConfigs::read(configs.get_system(), &HandsMotions::default())
    .get_hud("wpn_ak74_hud")
    .cloned()
    .expect("the rifle's hud")
}

fn read_hud(configs: &TextConfigSource, skeletons: &FixtureSkeletons) -> WeaponHudConfig {
  GameWeaponConfigs::read(configs, skeletons)
    .get_hud("wpn_ak74_hud")
    .cloned()
    .expect("the rifle's hud")
}

#[test]
fn leaves_the_firearms_untimed_and_reads_no_skeleton_without_the_hands_section() {
  let configs: TextConfigSource = configs(RIFLE);
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 0);
}

#[test]
fn leaves_the_firearms_untimed_and_reads_no_skeleton_where_the_hands_name_no_model() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}\n[actor_hud_05]\nancor_0 = l_hand\n"));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 0);
}

#[test]
fn leaves_the_firearms_untimed_where_the_hands_model_has_no_skeleton() {
  let configs: TextConfigSource = configs(&format!("{RIFLE}\n[actor_hud_05]\nvisual = hands\\missing\n"));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();

  assert_eq!(read_hud(&configs, &skeletons), untimed_hud(&configs));
  assert_eq!(skeletons.count_reads(), 1, "the model's skeleton is asked for once");
}

#[test]
fn asks_for_the_hands_models_skeleton_once_and_reads_the_firearms() {
  let configs: TextConfigSource = configs(&format!(
    "{RIFLE}\n[actor_hud_05]\nvisual = {}\n",
    FixtureSkeletons::VISUAL
  ));
  let skeletons: FixtureSkeletons = FixtureSkeletons::of_fixture();
  let weapons: WeaponConfigs = GameWeaponConfigs::read(&configs, &skeletons);

  assert!(weapons.get("wpn_ak74").is_some());
  assert_eq!(skeletons.count_reads(), 1);
}
