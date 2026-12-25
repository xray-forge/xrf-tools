use std::sync::Arc;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_effects::EffectDefinitions;
use xrf_game_inventory::ItemDefinitions;

/// Everything a tree's definition files say, each kind by the type its system declares.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Shared, as every game started and the screens listing items read one table.
  pub items: Arc<ItemDefinitions>,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, which keeps the issues: a new kind is one more field. `system`,
  /// the tree's resolved `system.ltx`, says the sections items are named by; `None` where it does not resolve.
  pub fn read(loader: &mut DefinitionLoader, system: Option<&ConfigFile>) -> Self {
    Self {
      effects: EffectDefinitions::read(loader, &AttributeRegistry::default()),
      items: Arc::new(ItemDefinitions::read(loader, system)),
    }
  }
}
