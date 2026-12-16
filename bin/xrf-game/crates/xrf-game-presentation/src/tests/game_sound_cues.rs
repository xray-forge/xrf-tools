use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_world::{WorldOneShotSound, WorldSoundKind};

use crate::sound::game_sound_cues::GameSoundCues;

fn actor() -> ObjectId {
  ObjectId::of_index(1)
}

fn cues() -> GameSoundCues {
  GameSoundCues::new(0.21, 0.6)
}

fn cue(kind: SoundKind) -> SoundCue {
  SoundCue {
    kind,
    reference: String::from("material\\dirt\\step\\dirt1"),
    object: actor(),
    position: Vec3::new(42.0, 0.5, 0.0),
    volume: 0.9,
  }
}

/// A `system.ltx` of `text`.
fn system(text: &str) -> ConfigFile {
  ConfigFile::parse("system.ltx", text).expect("the config reads")
}

#[test]
fn reads_the_first_person_volumes_from_hud_sound() {
  let file: ConfigFile = system("[hud_sound]\nhud_step_sound_vol_k = 0.21\nhud_sound_vol_k = 0.6\n");
  let mut issues: ConfigIssues = ConfigIssues::default();

  assert_eq!(
    GameSoundCues::of_system(&file, &mut issues),
    GameSoundCues::new(0.21, 0.6)
  );
  assert!(issues.iter().next().is_none());
}

#[test]
fn plays_at_full_volume_where_hud_sound_or_a_key_of_it_is_absent() {
  let mut issues: ConfigIssues = ConfigIssues::default();

  assert_eq!(
    GameSoundCues::of_system(&system("[actor]\n"), &mut issues),
    GameSoundCues::new(1.0, 1.0)
  );
  assert_eq!(
    GameSoundCues::of_system(&system("[hud_sound]\nhud_sound_vol_k = 0.6\n"), &mut issues),
    GameSoundCues::new(1.0, 0.6)
  );
  assert!(issues.iter().next().is_none(), "an absent section or key is no issue");
}

#[test]
fn plays_the_heard_actors_steps_from_the_listener_at_the_first_person_volume() {
  let heard: WorldOneShotSound = cues().hear(&cue(SoundKind::Step), Some(actor()));

  assert!(heard.is_2d);
  assert_eq!(heard.kind, WorldSoundKind::Footstep);
  // At the listener wherever the feet stand in the level: a 2D sound's place is from the listener, so the feet's own
  // would pan the step by where on the level the player is.
  assert_eq!(heard.position, [0.0; 3]);
  assert!((heard.volume - 0.9 * 0.21).abs() < 1e-6);
  assert_eq!(heard.reference, "material\\dirt\\step\\dirt1");
}

#[test]
fn places_steps_where_the_loop_did_while_the_listener_is_elsewhere() {
  let heard: WorldOneShotSound = cues().hear(&cue(SoundKind::Step), None);

  assert!(!heard.is_2d);
  assert_eq!(heard.position, [42.0, 0.5, 0.0]);
  assert_eq!(heard.volume, 0.9);
}

#[test]
fn places_the_heard_actors_impacts_in_the_level() {
  let heard: WorldOneShotSound = cues().hear(&cue(SoundKind::Collision), Some(actor()));

  assert!(!heard.is_2d);
  assert_eq!(heard.kind, WorldSoundKind::Impact);
  assert_eq!(heard.position, [42.0, 0.5, 0.0]);
  assert_eq!(heard.volume, 0.9);
}

#[test]
fn plays_every_sound_of_the_heard_actors_weapon_from_the_listener_at_the_hud_volume_and_others_in_the_level() {
  for kind in [
    SoundKind::WeaponDraw,
    SoundKind::WeaponHolster,
    SoundKind::WeaponShot,
    SoundKind::WeaponEmptyClick,
    SoundKind::WeaponReload,
  ] {
    let own: WorldOneShotSound = cues().hear(&cue(kind), Some(actor()));
    let other: WorldOneShotSound = cues().hear(&cue(kind), Some(ObjectId::of_index(2)));

    assert!(own.is_2d, "{kind:?}");
    assert_eq!(own.kind, WorldSoundKind::Weapon, "{kind:?}");
    assert_eq!(own.position, [0.0; 3], "{kind:?}");
    assert!((own.volume - 0.9 * 0.6).abs() < 1e-6, "{kind:?}");
    assert!(!other.is_2d, "{kind:?}");
    assert_eq!(other.kind, WorldSoundKind::Weapon, "{kind:?}");
    assert_eq!(other.position, [42.0, 0.5, 0.0], "{kind:?}");
    assert_eq!(other.volume, 0.9, "{kind:?}");
  }
}

#[test]
fn plays_the_heard_actors_item_use_from_the_listener_unscaled_and_others_in_the_level() {
  let own: WorldOneShotSound = cues().hear(&cue(SoundKind::ItemUse), Some(actor()));
  let other: WorldOneShotSound = cues().hear(&cue(SoundKind::ItemUse), Some(ObjectId::of_index(2)));

  assert!(own.is_2d);
  assert_eq!(own.kind, WorldSoundKind::Item);
  assert_eq!(own.position, [0.0; 3]);
  assert_eq!(own.volume, 0.9);
  assert!(!other.is_2d);
  assert_eq!(other.position, [42.0, 0.5, 0.0]);
}
