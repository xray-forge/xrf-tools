use xrf_game_archive::{Archived, StateEncoder, StateHasher, StateKeys, StateReadMode, StateReader};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::random::random_streams::RandomStreams;
use crate::tests::fixtures::record;
use crate::world::game_world::GameWorld;

fn world(seed: u64) -> GameWorld {
  GameWorld {
    objects: ObjectRegistry::default(),
    player: ObjectId::of_index(0),
    random: RandomStreams::new(seed),
    stores: (),
  }
}

fn encode(world: &GameWorld) -> Vec<u8> {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  world.write(&mut encoder);
  encoder.finish().expect("a save")
}

/// The world reads back strictly as it was, its random streams at their seed and its draws within the tick left out.
#[test]
fn writes_a_world_and_reads_it_back_the_same() {
  let mut drawn: GameWorld = world(7);

  assert!(drawn.objects.insert(ObjectId::of_index(0), record(), None));
  drawn.random.next(7, ObjectId::of_index(0), 2);

  let bytes: Vec<u8> = encode(&drawn);
  let keys: StateKeys<'_> = StateKeys::default();
  let read: GameWorld = StateReader::new(&bytes, StateReadMode::Strict, &keys)
    .and_then(|mut reader| reader.read_whole())
    .expect("the world reads back");

  assert_eq!(read.objects, drawn.objects);
  assert_eq!(read.random, world(7).random);
  assert_eq!(encode(&read), bytes);
  assert_eq!(StateHasher::hash_of(&read), StateHasher::hash_of(&drawn));
}

#[test]
fn digests_the_seed_but_not_the_ordinals_counted_within_a_tick() {
  let mut drawn: GameWorld = world(1);

  drawn.random.next(7, ObjectId::of_index(3), 2);

  assert_eq!(StateHasher::hash_of(&drawn), StateHasher::hash_of(&world(1)));
  assert_ne!(StateHasher::hash_of(&world(2)), StateHasher::hash_of(&world(1)));
}
