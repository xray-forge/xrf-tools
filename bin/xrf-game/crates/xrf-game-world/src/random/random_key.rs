use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

/// Key of a random stream under the game's seed.
///
/// It names the decision (`domain`, a `RandomAddress::domain` hash), the object, the tick, and the number of the
/// object's stream for that decision in the tick. Draws therefore never depend on other objects or on the order of
/// systems and threads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RandomKey {
  pub domain: u64,
  pub object: ObjectId,
  pub tick: u64,
  pub ordinal: u64,
}

impl RandomKey {
  /// Returns the address of the stream, with the object's raw id as its entity and the tick as its step.
  pub fn to_address(self) -> RandomAddress {
    RandomAddress {
      domain: self.domain,
      entity: self.object.get_raw(),
      step: self.tick,
      ordinal: self.ordinal,
    }
  }
}
