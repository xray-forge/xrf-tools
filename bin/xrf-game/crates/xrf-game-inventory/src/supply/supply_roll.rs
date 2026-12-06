use xrf_random::RandomStream;

/// Where and when an owner's supplies are rolled: the name of the level it stands on, which loadout lines may name, the
/// tick the items are made at, and the stream their picks and chances draw from.
pub struct SupplyRoll<'a> {
  pub level: &'a str,
  pub tick: u64,
  pub random: &'a mut RandomStream,
}
