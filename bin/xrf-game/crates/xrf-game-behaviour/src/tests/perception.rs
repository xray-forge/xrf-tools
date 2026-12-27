//! Memories of the tick's hits.

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;
use crate::tests::fixtures::Scene;

#[test]
fn remembers_who_struck_when_where_and_how_hard() {
  let mut scene: Scene = Scene::new();

  scene.step(7, &[Scene::hit(3, 1, 0.4)], &[]);

  assert_eq!(
    scene.memories.get(ObjectId::of_index(1)),
    Some(&CreatureMemory {
      stimuli: vec![Stimulus {
        subject: ObjectId::of_index(3),
        sense: Sense::Hit,
        tick: 7,
        position: Vec3::new(3.0, 0.0, 0.0),
        strength: 0.4,
      }],
    })
  );
  assert_eq!(scene.memories.len(), 1, "the striker remembers nothing");
}

#[test]
fn gives_no_row_to_the_player_the_dead_the_offline_or_one_remembering_or_noticing_nothing() {
  let mut scene: Scene = Scene::new();

  scene.kill(2);
  scene.objects.take_offline(ObjectId::of_index(3));

  let numb: u32 = scene.add("numb", 1);
  let blind: u32 = scene.add("crow", 1);

  scene.step(
    1,
    &[
      Scene::hit(4, Scene::PLAYER, 1.0),
      Scene::hit(4, 2, 1.0),
      Scene::hit(4, 3, 1.0),
      Scene::hit(4, numb, 1.0),
      Scene::hit(4, blind, 1.0),
    ],
    &[],
  );

  assert!(scene.memories.is_empty());
}

#[test]
fn remembers_a_dead_striker_but_neither_itself_nor_what_is_no_creature() {
  let mut scene: Scene = Scene::new();
  let anomaly: ObjectId = Scene::create(&mut scene.objects, "stalker", Scene::SIZE);

  scene.step(
    1,
    &[Scene::hit(1, 1, 1.0), Scene::hit(anomaly.get_index(), 1, 1.0)],
    &[],
  );

  assert_eq!(scene.recall(1), None);

  scene.kill(2);
  scene.step(2, &[Scene::hit(2, 1, 1.0)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 2, 1.0)]));
}

#[test]
fn keeps_the_newest_of_a_subject_and_the_strongest_of_its_tick() {
  let mut scene: Scene = Scene::new();

  scene.step(
    1,
    &[Scene::hit(2, 1, 0.3), Scene::hit(2, 1, 0.9), Scene::hit(2, 1, 0.5)],
    &[],
  );

  assert_eq!(scene.recall(1), Some(vec![(2, 1, 0.9)]), "the strongest of the tick");

  scene.step(2, &[Scene::hit(2, 1, 0.1)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 2, 0.1)]), "the newest, though weaker");
}

#[test]
fn loses_the_oldest_to_a_new_subject_at_the_cap() {
  let mut scene: Scene = Scene::new();

  scene.step(1, &[Scene::hit(2, 1, 0.2)], &[]);
  scene.step(2, &[Scene::hit(3, 1, 0.3)], &[]);
  // Struck again, the first is no longer the oldest.
  scene.step(3, &[Scene::hit(2, 1, 0.2)], &[]);
  scene.step(4, &[Scene::hit(4, 1, 0.4)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 3, 0.2), (4, 4, 0.4)]));
}

#[test]
fn drops_the_row_of_a_creature_told_dead_unless_it_lives_again() {
  let mut scene: Scene = Scene::new();

  scene.step(1, &[Scene::hit(3, 1, 0.5), Scene::hit(3, 2, 0.5)], &[]);
  scene.kill(1);
  scene.step(2, &[Scene::hit(3, 1, 0.5)], &[1, 2]);

  assert_eq!(scene.recall(1), None);
  assert_eq!(scene.recall(2), Some(vec![(3, 1, 0.5)]), "revived before the step");
}
