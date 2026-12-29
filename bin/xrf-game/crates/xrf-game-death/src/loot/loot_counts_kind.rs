use xrf_game_definition::DefinitionKind;

/// Definition kind of loot counts.
#[derive(Clone, Copy, Debug)]
pub struct LootCountsKind;

impl DefinitionKind for LootCountsKind {
  const NAME: &'static str = "loot_counts";
}
