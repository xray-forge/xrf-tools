use xrf_hash::Fnv1a;

/// Stream address beside the seed: what the numbers decide, for which entity, at which step, and which of that
/// entity's streams for the decision at the step. Streams differing in any part are independent, so draw order and
/// threads do not matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RandomAddress {
  /// Kind of decision the numbers make ([`RandomAddress::domain`] names one).
  pub domain: u64,
  /// Deciding entity, such as an object id or a cell; zero for none.
  pub entity: u64,
  /// Simulation tick.
  pub step: u64,
  /// Which of the entity's streams for the decision at the step, from 0, where it decides more than once.
  pub ordinal: u64,
}

impl RandomAddress {
  /// Returns the domain for `name`, its 64-bit FNV-1a hash, so domains need no shared list.
  pub const fn domain(name: &str) -> u64 {
    Fnv1a::of(name.as_bytes())
  }
}
