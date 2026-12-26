use xrf_random::RandomStream;

/// Level name and random stream of one roll of an owner's supplies. Loadout lines may limit their levels.
pub struct SupplyRoll<'a> {
  pub level: &'a str,
  pub random: &'a mut RandomStream,
}
