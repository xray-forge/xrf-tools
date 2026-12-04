use xrf_game_objects::ObjectId;
use xrf_game_sound::{SoundCue, SoundCueKind};
use xrf_math::glam::Vec3;
use xrf_world::{WorldOneShotSound, WorldSoundKind};

use crate::sound::game_sound_cues::GameSoundCues;

fn actor() -> ObjectId {
  ObjectId::of_index(1)
}

fn cue(kind: SoundCueKind) -> SoundCue {
  SoundCue {
    kind,
    reference: String::from("material\\dirt\\step\\dirt1"),
    object: actor(),
    position: Vec3::new(42.0, 0.5, 0.0),
    volume: 0.9,
  }
}

#[test]
fn plays_the_heard_actors_steps_from_the_listener_at_the_first_person_volume() {
  let heard: WorldOneShotSound = GameSoundCues::new(0.21).hear(&cue(SoundCueKind::Footstep), Some(actor()));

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
  let heard: WorldOneShotSound = GameSoundCues::new(0.21).hear(&cue(SoundCueKind::Footstep), None);

  assert!(!heard.is_2d);
  assert_eq!(heard.position, [42.0, 0.5, 0.0]);
  assert_eq!(heard.volume, 0.9);
}

#[test]
fn places_the_heard_actors_impacts_in_the_level() {
  let heard: WorldOneShotSound = GameSoundCues::new(0.21).hear(&cue(SoundCueKind::Impact), Some(actor()));

  assert!(!heard.is_2d);
  assert_eq!(heard.kind, WorldSoundKind::Impact);
  assert_eq!(heard.position, [42.0, 0.5, 0.0]);
  assert_eq!(heard.volume, 0.9);
}
