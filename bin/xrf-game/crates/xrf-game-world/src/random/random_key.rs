use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

/// Where one random stream of the game stands under its seed: what it decides (`domain`, a `RandomAddress::domain`
/// hash), for which object, at which tick, and which of that object's streams for the decision at the tick. Draws keyed
/// so depend on nothing else, neither on other objects' draws nor on the order systems or threads run in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RandomKey {
  pub domain: u64,
  pub object: ObjectId,
  pub tick: u64,
  pub ordinal: u64,
}

impl RandomKey {
  /// Returns the stream's address: the object's raw id is its entity and the tick its step.
  pub fn to_address(self) -> RandomAddress {
    RandomAddress {
      domain: self.domain,
      entity: self.object.get_raw(),
      step: self.tick,
      ordinal: self.ordinal,
    }
  }
}
