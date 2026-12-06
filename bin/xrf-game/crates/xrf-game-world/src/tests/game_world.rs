use xrf_game_objects::{ObjectId, ObjectRegistry, StateHasher};

use crate::archive::field_list_archive::FieldListArchive;
use crate::archive::state_field::StateField;
use crate::random::random_streams::RandomStreams;
use crate::world::game_world::GameWorld;

fn world(seed: u64) -> GameWorld {
  GameWorld {
    objects: ObjectRegistry::default(),
    player: ObjectId::of_index(0),
    random: RandomStreams::new(seed),
    stores: (),
  }
}

fn saved(name: &'static str) -> StateField {
  StateField { name, transient: None }
}

#[test]
fn names_every_part_saved() {
  let mut archive: FieldListArchive = FieldListArchive::default();

  world(1).archive(&mut archive);

  assert_eq!(archive.fields, [saved("objects"), saved("player"), saved("random")]);
}

#[test]
fn digests_the_seed_but_not_the_ordinals_counted_within_a_tick() {
  let mut drawn: GameWorld = world(1);

  drawn.random.next(7, ObjectId::of_index(3), 2);

  assert_eq!(StateHasher::hash_of(&drawn), StateHasher::hash_of(&world(1)));
  assert_ne!(StateHasher::hash_of(&world(2)), StateHasher::hash_of(&world(1)));
}
