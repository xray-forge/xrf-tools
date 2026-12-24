use xrf_game_config::{ConfigFile, ConfigIssues, Severity};

use crate::config::weapon_configs::WeaponConfigs;
use crate::hud::hands_motions::HandsMotions;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motion_alias::HudMotionAlias;
use crate::hud::hud_motions::HudMotions;
use crate::hud::weapon_hud_config::WeaponHudConfig;
use crate::tests::fixtures::{RIFLE_HUD, configs, motion};

#[test]
fn a_line_splits_into_hands_item_rate_and_early_end() {
  assert_eq!(
    HudMotionAlias::parse(" hand_reload , wpn_reload, 1.5, 0.2"),
    Some(HudMotionAlias {
      base: String::from("hand_reload"),
      item: Some(String::from("wpn_reload")),
      speed: 1.5,
      end: 0.2,
    })
  );
  assert_eq!(
    HudMotionAlias::parse("hand_idle, hand_idle").map(|it| it.item),
    Some(None),
    "an item motion of the hands' name plays the drawn variant"
  );
  assert_eq!(HudMotionAlias::parse(" , wpn_idle"), None);
}

#[test]
fn a_motion_holding_at_its_end_lasts_its_length_over_the_rates_less_its_early_end() {
  let configs: WeaponConfigs = configs();
  let motions: &HudMotions = &configs.get_hud(RIFLE_HUD).expect("read").motions;
  let reload: &[HudMotion] = motions.get_variants("anm_reload");

  assert_eq!(reload.len(), 2, "the base and its second variant");
  assert_eq!(
    reload[0],
    HudMotion {
      motion: String::from("hand_reload"),
      item_motion: String::from("wpn_reload"),
      speed: 2.0,
      duration: Some(1400),
      marks: vec![(String::from("reload"), 1250)],
    }
  );
  assert_eq!(reload[1].motion, "hand_reload2");
  assert_eq!(reload[1].duration, Some(650));
  assert_eq!(motions.get("anm_shots", 0).and_then(|it| it.duration), Some(200));
}

#[test]
fn a_loop_never_ends_and_a_missing_base_plays_the_lowered_hands() {
  let configs: WeaponConfigs = configs();
  let motions: &HudMotions = &configs.get_hud(RIFLE_HUD).expect("read").motions;

  assert_eq!(motions.get("anm_idle", 0).and_then(|it| it.duration), None);
  assert_eq!(
    motions
      .get("anm_idle_aim", 0)
      .map(|it| (it.motion.as_str(), it.item_motion.as_str())),
    Some(("hand_idle_doun", "hand_idle_doun"))
  );
  assert!(motions.has("anm_idle_aim"));
  assert!(!motions.has("anm_reload_empty"));
}

#[test]
fn a_motion_the_hands_lack_is_a_warning_with_the_fallback_and_a_failure_without_it() {
  let read = |hands: &[&str]| -> Vec<(Option<String>, Severity)> {
    let file: ConfigFile = ConfigFile::parse("system.ltx", "[hud]\nanm_idle = hand_idle\nanm_show = hand_none\n")
      .expect("the hud section parses");
    let hands: HandsMotions = HandsMotions::new(hands.iter().map(|name| (String::from(*name), motion(1.0, true))));
    let mut issues: ConfigIssues = ConfigIssues::default();

    WeaponHudConfig::read(
      &mut file.require_section("hud", &mut issues).expect("the section"),
      &hands,
    );
    // The section places nothing, which is the placement's to say.
    issues
      .iter()
      .filter(|issue| issue.key.as_deref().is_some_and(|key| key.starts_with("anm_")))
      .map(|issue| (issue.key.clone(), issue.severity))
      .collect()
  };
  let show: Option<String> = Some(String::from("anm_show"));

  assert_eq!(read(&["hand_idle"]), [(show.clone(), Severity::Failure)]);
  assert_eq!(read(&["hand_idle", "hand_idle_doun"]), [(show, Severity::Warning)]);
  assert_eq!(read(&[]), [], "hands that did not read are an issue of their own");
}
