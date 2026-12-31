//! Memories of the tick's sounds.

use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;
use crate::tests::fixtures::Scene;

fn hear_step(volume: f32) -> [Option<f32>; 5] {
  let mut scene: Scene = Scene::new();

  scene.step_sounds(1, &[Scene::cue(3, SoundKind::Step, Scene::SOUND, volume)]);

  [1, 2, 3, 4, 5].map(|creature| scene.recall_senses(creature).first().map(|(_, _, strength)| *strength))
}

#[test]
fn remembers_who_made_a_sound_where_it_stood_and_how_strong_it_came() {
  let mut scene: Scene = Scene::new();

  scene.step_sounds(7, &[Scene::cue(3, SoundKind::Step, Scene::SOUND, 1.0)]);

  assert_eq!(
    scene.memories.get(ObjectId::of_index(1)),
    Some(&CreatureMemory {
      stimuli: vec![Stimulus {
        subject: ObjectId::of_index(3),
        sense: Sense::Sound(SoundKind::Step),
        tick: 7,
        position: Vec3::new(3.0, 0.0, 0.0),
        strength: 0.75,
      }],
    })
  );
}

#[test]
fn remembers_an_explosion_where_it_went_off_and_not_where_whoever_set_it_off_stood() {
  let mut scene: Scene = Scene::new();

  scene.step_sounds(7, &[Scene::cue(3, SoundKind::Explosion, Scene::SOUND, 1.0)]);

  let memory: &CreatureMemory = scene.memories.get(ObjectId::of_index(1)).expect("it heard");

  assert_eq!(memory.stimuli[0].subject, ObjectId::of_index(3));
  assert_eq!(memory.stimuli[0].position, Vec3::X * 2.0);
}

/// The sound stands 2 m along and carries 4 m, so the creatures stand 1, 0, 1, 2 and 3 m from it.
#[test]
fn fades_a_sound_evenly_to_its_range_and_by_its_volume() {
  assert_eq!(hear_step(1.0), [Some(0.75), Some(1.0), None, Some(0.5), Some(0.25)]);
  assert_eq!(
    hear_step(2.0),
    [Some(1.5), Some(2.0), None, Some(1.0), Some(0.5)],
    "louder than its own volume it carries no farther"
  );
  assert_eq!(
    hear_step(0.5),
    [Some(0.375), Some(0.5), None, Some(0.25), None],
    "at half its volume it carries half as far, the one on its edge hearing it"
  );
}

#[test]
fn hears_nothing_at_the_far_edge_where_a_sound_has_faded_nor_past_it() {
  let mut scene: Scene = Scene::new();
  let edge: u32 = scene.add("boar", 6);
  let past: u32 = scene.add("stalker", 7);

  scene.step_sounds(1, &[Scene::cue(3, SoundKind::WeaponShot, Scene::SOUND, 1.0)]);

  assert_eq!(scene.recall(edge), None);
  assert_eq!(scene.recall(past), None);
}

#[test]
fn hears_no_sound_carrying_under_a_tenth_of_a_metre_nor_one_that_does_not_read() {
  let mut scene: Scene = Scene::new();
  let shot = |reference: &str, volume: f32| Scene::cue(3, SoundKind::WeaponShot, reference, volume);

  scene.step_sounds(
    1,
    &[shot(Scene::FAINT, 0.9), shot("missing", 1.0), shot(Scene::SOUND, 0.0)],
  );

  assert!(scene.memories.is_empty());

  scene.step_sounds(2, &[shot(Scene::FAINT, 1.0)]);

  assert_eq!(scene.memories.len(), 1, "the one creature the sound stands at");
}

#[test]
fn a_monster_hears_a_shot_whole_within_its_distance_and_nothing_past_it() {
  let mut scene: Scene = Scene::new();
  let near: u32 = scene.add("boar", 4);
  let far: u32 = scene.add("boar", 5);

  scene.step_sounds(
    1,
    &[
      Scene::cue(3, SoundKind::WeaponShot, Scene::SOUND, 0.9),
      Scene::cue(3, SoundKind::Step, Scene::SOUND, 0.9),
    ],
  );

  assert_eq!(
    scene.recall_senses(near),
    [("weaponShot", 3, 1.0)],
    "the step's 0.45 is under its threshold"
  );
  assert_eq!(scene.recall(far), None, "in the sound's range and past its own");
}

#[test]
fn neither_the_maker_the_player_the_dead_nor_the_offline_hear_and_no_thing_is_heard() {
  let mut scene: Scene = Scene::new();

  scene.kill(2);
  scene.objects.take_offline(ObjectId::of_index(4));
  scene.step_sounds(1, &[Scene::cue(3, SoundKind::WeaponShot, Scene::SOUND, 1.0)]);

  assert_eq!(
    [Scene::PLAYER, 1, 2, 3, 4, 5].map(|creature| scene.recall(creature).is_some()),
    [false, true, false, false, false, true]
  );

  let mut scene: Scene = Scene::new();
  let anomaly: ObjectId = Scene::create(&mut scene.objects, "stalker", 3);

  scene.step_sounds(
    1,
    &[Scene::cue(anomaly.get_index(), SoundKind::Collision, Scene::SOUND, 1.0)],
  );

  assert!(scene.memories.is_empty());

  scene.kill(3);
  scene.step_sounds(2, &[Scene::cue(3, SoundKind::WeaponShot, Scene::SOUND, 1.0)]);

  assert!(scene.recall(1).is_some(), "a maker dead since is heard");
}

#[test]
fn a_step_replaces_the_step_before_and_leaves_the_shot() {
  let mut scene: Scene = Scene::new();
  let cue = |kind: SoundKind, volume: f32| Scene::cue(3, kind, Scene::SOUND, volume);

  scene.step_sounds(1, &[cue(SoundKind::WeaponShot, 1.0), cue(SoundKind::Step, 1.0)]);
  scene.step_sounds(
    2,
    &[
      cue(SoundKind::Step, 0.8),
      cue(SoundKind::Step, 1.2),
      cue(SoundKind::Step, 1.0),
    ],
  );

  assert_eq!(
    scene.recall(2),
    Some(vec![(3, 1, 10.0), (3, 2, 1.2)]),
    "the shot, then the strongest step of the newest tick"
  );
}

#[test]
fn sounds_of_every_kind_share_one_count_apart_from_the_hits() {
  let mut scene: Scene = Scene::new();
  let heard: Vec<SoundCue> = [
    SoundKind::Step,
    SoundKind::WeaponDraw,
    SoundKind::WeaponShot,
    SoundKind::WeaponReload,
  ]
  .map(|kind| Scene::cue(3, kind, Scene::SOUND, 1.0))
  .into();

  scene.step(1, &[Scene::hit(3, 2, 0.5), Scene::hit(4, 2, 0.5)], &[]);
  scene.step_sounds(2, &heard);

  assert_eq!(
    scene
      .recall_senses(2)
      .iter()
      .map(|(sense, ..)| *sense)
      .collect::<Vec<&str>>(),
    ["hit", "hit", "weaponDraw", "weaponShot", "weaponReload"],
    "the oldest sound left, and no hit"
  );

  let numb: u32 = scene.add("numb", 2);

  scene.step_sounds(3, &heard);

  assert_eq!(scene.recall(numb), None, "a section remembering no sound has no row");
}
