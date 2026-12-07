use xrf_random::RandomStream;

/// Where an owner's supplies are rolled: the name of the level it stands on, which loadout lines may name, and the
/// stream their picks and chances draw from.
pub struct SupplyRoll<'a> {
  pub level: &'a str,
  pub random: &'a mut RandomStream,
}
