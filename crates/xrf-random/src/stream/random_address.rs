use xrf_hash::Fnv1a;

/// Stream address under a seed. Streams that differ in any part are independent, so draw order and threads do not
/// matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RandomAddress {
  /// Kind of decision, as [`RandomAddress::domain`] names it.
  pub domain: u64,
  /// Deciding entity, such as an object id or a cell; zero for none.
  pub entity: u64,
  /// Simulation tick.
  pub step: u64,
  /// Index from 0 among the entity's streams for the same decision and step.
  pub ordinal: u64,
}

impl RandomAddress {
  /// Returns the domain for `name`, its 64-bit FNV-1a hash, so domains need no shared list.
  pub const fn domain(name: &str) -> u64 {
    Fnv1a::of(name.as_bytes())
  }
}
