use std::collections::BTreeMap;

use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;
use xrf_random::RandomStream;

use crate::random::random_key::RandomKey;

/// The game's random streams under its seed, each at a `RandomKey`. `get` creates the stream at a whole key; `next`
/// numbers an object's streams for one decision within a tick, from 0 in the order that object asks, so one object's
/// draws never shift another's.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub struct RandomStreams {
  /// Required: a save without it would draw every stream from seed zero, a different game.
  #[archived(required)]
  seed: u64,
  /// Tick the ordinals count in, and the next ordinal of each domain and object asked in it.
  #[archived(transient = "counted within one tick and started over at the next, so between ticks it steers no draw")]
  tick: u64,
  #[archived(transient = "counted within one tick, as `tick`")]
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

  /// Returns the game's seed, for streams addressed without an object or ordinal.
  pub fn get_seed(&self) -> u64 {
    self.seed
  }

  /// Creates the stream at `key`.
  pub fn get(&self, key: RandomKey) -> RandomStream {
    RandomStream::new(self.seed, key.to_address())
  }

  /// Creates `object`'s next stream for `domain` at `tick`: ordinal 0 for its first ask in the tick, each further ask
  /// the next. A later tick starts every count over; every system asks at the tick being stepped, so the tick never
  /// goes back, which would start counts over and hand out the tick's streams again.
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
