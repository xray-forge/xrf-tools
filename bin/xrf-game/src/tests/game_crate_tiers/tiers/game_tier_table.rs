use crate::tests::game_crate_tiers::tiers::tier::{TIERS, Tier};

#[test]
fn names_in_each_row_only_tiers_of_the_table() {
  for (index, tier) in TIERS.iter().enumerate() {
    assert!(
      TIERS[..index].iter().all(|earlier| earlier.name != tier.name),
      "tier {} has two rows",
      tier.name
    );

    for named in tier.names {
      assert!(
        Tier::find(named).is_some(),
        "tier {} names tier {named}, which the table does not hold",
        tier.name
      );
    }
  }
}
