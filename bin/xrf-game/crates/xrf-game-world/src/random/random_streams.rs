use xrf_collections::BTreeMap;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_random::RandomStream;

use crate::random::random_key::RandomKey;

/// Random streams of the game under its seed, each at a [`crate::RandomKey`].
///
/// [`Self::next`] numbers an object's streams for one decision within a tick from 0, so its draws never shift another
/// object's.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub struct RandomStreams {
  /// Required, since a save read without it would draw from seed zero.
  #[state(required)]
  seed: u64,
  /// Tick of the counts in `ordinals`, which hold the next number for each domain and object.
  #[state(transient = "counted within one tick and started over at the next, so between ticks it steers no draw")]
  tick: u64,
  #[state(transient = "counted within one tick, as `tick`")]
  ordinals: BTreeMap<(u64, ObjectId), u64>,
}

impl RandomStreams {
  pub fn new(seed: u64) -> Self {
    Self {
      seed,
      tick: 0,
      ordinals: BTreeMap::new(),
    }
  }

  /// Returns the game's seed, for streams without an object or a number.
  pub fn get_seed(&self) -> u64 {
    self.seed
  }

  /// Creates the stream at `key`.
  pub fn get(&self, key: RandomKey) -> RandomStream {
    RandomStream::new(self.seed, key.to_address())
  }

  /// Creates the next stream of `object` for `domain` at `tick`, numbered from 0 within the tick.
  ///
  /// A later tick restarts the counts. `tick` must never go back, since that would repeat the streams of a tick.
  pub fn next(&mut self, domain: u64, object: ObjectId, tick: u64) -> RandomStream {
    debug_assert!(
      tick >= self.tick,
      "random streams asked at tick {tick} after tick {}",
      self.tick
    );

    if tick != self.tick {
      self.tick = tick;
      self.ordinals.clear();
    }

    let next: &mut u64 = self.ordinals.entry((domain, object)).or_insert(0);
    let ordinal: u64 = *next;

    *next += 1;

    self.get(RandomKey {
      domain,
      object,
      tick,
      ordinal,
    })
  }
}
