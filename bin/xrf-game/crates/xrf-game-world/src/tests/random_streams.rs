use xrf_game_objects::ObjectId;
use xrf_random::{RandomAddress, RandomStream};

use crate::random::random_key::RandomKey;
use crate::random::random_streams::RandomStreams;

const DOMAIN: u64 = RandomAddress::domain("test");

fn first(mut stream: RandomStream) -> u64 {
  stream.next_u64()
}

#[test]
fn numbers_each_objects_streams_apart_from_every_other_objects() {
  let (one, two): (ObjectId, ObjectId) = (ObjectId::of_index(1), ObjectId::of_index(2));
  let mut alone: RandomStreams = RandomStreams::new(9);
  let mut mixed: RandomStreams = RandomStreams::new(9);

  let alone_draws: Vec<u64> = (0..3).map(|_| first(alone.next(DOMAIN, one, 5))).collect();
  // Draws of another object in between do not shift the first object's streams.
  let mixed_draws: Vec<u64> = (0..3)
    .map(|_| {
      first(mixed.next(DOMAIN, two, 5));
      first(mixed.next(DOMAIN, one, 5))
    })
    .collect();

  assert_eq!(alone_draws, mixed_draws);
  assert_ne!(alone_draws[0], alone_draws[1]);
  assert_eq!(
    alone_draws[2],
    first(alone.get(RandomKey {
      domain: DOMAIN,
      object: one,
      tick: 5,
      ordinal: 2,
    }))
  );
}

#[test]
fn starts_the_ordinals_over_at_each_tick() {
  let object: ObjectId = ObjectId::of_index(4);
  let mut streams: RandomStreams = RandomStreams::new(3);

  first(streams.next(DOMAIN, object, 1));
  first(streams.next(DOMAIN, object, 1));

  let at_next_tick: u64 = first(streams.next(DOMAIN, object, 2));

  assert_eq!(
    at_next_tick,
    first(streams.get(RandomKey {
      domain: DOMAIN,
      object,
      tick: 2,
      ordinal: 0,
    }))
  );
}
