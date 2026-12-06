use crate::config::weapon_configs::WeaponConfigs;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motion_alias::HudMotionAlias;
use crate::hud::hud_motions::HudMotions;
use crate::tests::fixtures::{RIFLE_HUD, configs};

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
