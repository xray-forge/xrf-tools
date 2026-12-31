use std::sync::Arc;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_sound_definition::SoundDefinitions;
use xrf_world::{WorldOneShotSound, WorldSoundKind, WorldSoundSettings};

use crate::sound::game_sound_cues::GameSoundCues;

fn actor() -> ObjectId {
  ObjectId::of_index(1)
}

const VOLUMES: &str = "[hud_sound]\nhud_step_sound_vol_k = 0.21\nhud_sound_vol_k = 0.6\n";

fn cues_of(definitions: &str) -> GameSoundCues {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("sounds.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  };
  let sounds: SoundDefinitions = SoundDefinitions::read(&[layer], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  GameSoundCues::of_system(&system(VOLUMES), Arc::new(sounds), &mut ConfigIssues::default())
}

/// Returns the one sound that `cue` plays by its path.
fn hear(cue: &SoundCue, listener: Option<ObjectId>) -> WorldOneShotSound {
  let mut heard: Vec<WorldOneShotSound> = cues_of("").hear(cue, listener);

  assert_eq!(heard.len(), 1);

  heard.remove(0)
}

fn cue(kind: SoundKind) -> SoundCue {
  SoundCue {
    kind,
    reference: SoundReference::Path(String::from("material\\dirt\\step\\dirt1")),
    object: actor(),
    position: Vec3::new(42.0, 0.5, 0.0),
    volume: 0.9,
  }
}

fn system(text: &str) -> ConfigFile {
  ConfigFile::parse("system.ltx", text).expect("the config reads")
}

#[test]
fn plays_at_full_volume_where_hud_sound_or_a_key_of_it_is_absent() {
  for (text, volume) in [("[actor]\n", 0.9), ("[hud_sound]\nhud_step_sound_vol_k = 0.5\n", 0.9)] {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut cues: GameSoundCues = GameSoundCues::of_system(&system(text), Arc::default(), &mut issues);

    assert_eq!(cues.hear(&cue(SoundKind::WeaponShot), Some(actor()))[0].volume, volume);
    assert!(issues.iter().next().is_none(), "an absent section or key is no issue");
  }
}

#[test]
fn plays_the_heard_actors_steps_from_the_listener_at_the_first_person_volume() {
  let heard: WorldOneShotSound = hear(&cue(SoundKind::Step), Some(actor()));

  assert!(heard.is_2d);
  assert_eq!(heard.kind, WorldSoundKind::Footstep);
  // A 2D sound's position is relative to the listener, so the feet's level position would pan the step.
  assert_eq!(heard.position, [0.0; 3]);
  assert!((heard.volume - 0.9 * 0.21).abs() < 1e-6);
  assert_eq!(heard.reference, "material\\dirt\\step\\dirt1");
}

#[test]
fn places_steps_where_the_loop_did_while_the_listener_is_elsewhere() {
  let heard: WorldOneShotSound = hear(&cue(SoundKind::Step), None);

  assert!(!heard.is_2d);
  assert_eq!(heard.position, [42.0, 0.5, 0.0]);
  assert_eq!(heard.volume, 0.9);
}

#[test]
fn places_the_heard_actors_impacts_and_explosions_in_the_level() {
  for (kind, played) in [
    (SoundKind::Collision, WorldSoundKind::Impact),
    (SoundKind::Explosion, WorldSoundKind::Explosion),
  ] {
    let heard: WorldOneShotSound = hear(&cue(kind), Some(actor()));

    assert!(!heard.is_2d, "{kind:?}");
    assert_eq!(heard.kind, played);
    assert_eq!(heard.position, [42.0, 0.5, 0.0], "{kind:?}");
    assert_eq!(heard.volume, 0.9, "{kind:?}");
  }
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
    let own: WorldOneShotSound = hear(&cue(kind), Some(actor()));
    let other: WorldOneShotSound = hear(&cue(kind), Some(ObjectId::of_index(2)));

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
  let own: WorldOneShotSound = hear(&cue(SoundKind::ItemUse), Some(actor()));
  let other: WorldOneShotSound = hear(&cue(SoundKind::ItemUse), Some(ObjectId::of_index(2)));

  assert!(own.is_2d);
  assert_eq!(own.kind, WorldSoundKind::Item);
  assert_eq!(own.position, [0.0; 3]);
  assert_eq!(own.volume, 0.9);
  assert!(!other.is_2d);
  assert_eq!(other.position, [42.0, 0.5, 0.0]);
}

fn definition_cue(name: &str) -> SoundCue {
  SoundCue {
    reference: SoundReference::Definition(String::from(name)),
    ..cue(SoundKind::WeaponShot)
  }
}

#[test]
fn plays_every_layer_of_a_sound_by_the_settings_of_the_layer() {
  let mut cues: GameSoundCues = cues_of(
    "[sound.shot]\nfiles = sounds\\weapons\\shot.ogg\nmin_distance = 5\nmax_distance = 200\n\
     volume = 0.8\nnoise_distance = 90\n\
     layers.far.files = sounds\\weapons\\far.ogg\nlayers.far.min_distance = 80\n\
     layers.far.max_distance = 300\nlayers.far.volume = 0.5\nlayers.far.is_occluded = false\n",
  );
  let heard: Vec<WorldOneShotSound> = cues.hear(&definition_cue("shot"), None);
  let settings = |min_distance: f32, max_distance: f32, base_volume: f32, is_occluded: bool| {
    Some(WorldSoundSettings {
      min_distance,
      max_distance,
      base_volume,
      is_occluded,
    })
  };

  assert_eq!(heard.len(), 2);
  assert_eq!(heard[0].reference, "sounds\\weapons\\shot.ogg");
  assert_eq!(heard[0].settings, settings(5.0, 200.0, 0.8, true));
  assert_eq!(heard[1].reference, "sounds\\weapons\\far.ogg");
  assert_eq!(heard[1].settings, settings(80.0, 300.0, 0.5, false));
  assert!(heard.iter().all(|it| it.position == [42.0, 0.5, 0.0]));
  assert!(
    heard.iter().all(|it| it.volume == 0.9 && it.frequency == 1.0),
    "a sound without variation plays alike"
  );
  assert!(cues.hear(&definition_cue("other"), None).is_empty());
}

#[test]
fn never_plays_the_same_recording_twice_in_a_row_and_plays_them_all() {
  let mut cues: GameSoundCues = cues_of(
    "[sound.shot]\nfiles = sounds\\shot_1.ogg, sounds\\shot_2.ogg, sounds\\shot_3.ogg\n\
     min_distance = 5\nmax_distance = 200\nnoise_distance = 90\n",
  );
  let mut played: Vec<String> = (0..60)
    .map(|_| cues.hear(&definition_cue("shot"), None).remove(0).reference)
    .collect();

  assert!(played.windows(2).all(|pair| pair[0] != pair[1]), "{played:?}");
  played.sort();
  played.dedup();
  assert_eq!(
    played,
    ["sounds\\shot_1.ogg", "sounds\\shot_2.ogg", "sounds\\shot_3.ogg"]
  );
}

#[test]
fn varies_the_pitch_and_volume_of_a_play_within_their_bounds_and_alike_for_every_layer() {
  let mut cues: GameSoundCues = cues_of(
    "[sound.shot]\nfiles = sounds\\shot.ogg\nmin_distance = 5\nmax_distance = 200\nnoise_distance = 90\npitch_variation = 0.1\n\
     volume_variation = 0.2\nlayers.far.files = sounds\\far.ogg\n",
  );
  let plays: Vec<Vec<WorldOneShotSound>> = (0..60).map(|_| cues.hear(&definition_cue("shot"), None)).collect();

  for play in &plays {
    assert_eq!(play[0].frequency, play[1].frequency);
    assert_eq!(play[0].volume, play[1].volume);
    assert!((0.9..=1.1).contains(&play[0].frequency), "{play:?}");
    assert!((0.72..=1.081).contains(&play[0].volume), "{play:?}");
  }

  assert!(
    plays
      .windows(2)
      .any(|pair| pair[0][0].frequency != pair[1][0].frequency)
  );
  assert!(plays.windows(2).any(|pair| pair[0][0].volume != pair[1][0].volume));
}
