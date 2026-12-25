use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_effects::EffectDefinitions;
use xrf_game_inventory::{ItemConfigs, ItemDefinition};

/// Everything a tree's definition files say, each kind by the type its system declares.
#[derive(Clone, Debug, Default)]
pub struct GameDefinitions {
  pub effects: EffectDefinitions,
  /// Each item by the section it is made of.
  pub items: BTreeMap<String, ItemDefinition>,
}

impl GameDefinitions {
  /// Reads every kind the game knows from `loader`, which keeps the issues: a new kind is one more field.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    Self {
      effects: EffectDefinitions::read(loader, &AttributeRegistry::default()),
      items: loader.read::<ItemDefinition>(),
    }
  }

  /// Warns `loader`, which read these, of what they define that `system` has nothing of.
  pub fn check(&self, system: &ConfigFile, loader: &mut DefinitionLoader) {
    ItemConfigs::check_definitions(system, &self.items, loader);
  }
}
