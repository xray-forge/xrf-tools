use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_contract::BoneGroupCheck;
use xrf_game_definition::DefinitionLoader;

use crate::definition::armor_definition::ArmorDefinition;

/// Outfits and helmets of a game by section, read once with its definitions.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ArmorDefinitions {
  armors: BTreeMap<String, ArmorDefinition>,
}

impl ArmorDefinitions {
  /// Reads every armour of `loader`. `sections` gives the sections of the items.
  ///
  /// Reports a failure for a plate over no bone, and for a bone under two plates.
  pub fn read(loader: &mut DefinitionLoader, sections: &SectionNames) -> Self {
    let armors: BTreeMap<String, ArmorDefinition> = loader.read::<ArmorDefinition>();

    for (name, armor) in &armors {
      BoneGroupCheck {
        name,
        path: "bullets.plates",
      }
      .run::<ArmorDefinition>(loader, armor.bullets.plates.iter().map(|plate| plate.bones.as_slice()));
    }

    Self {
      armors: sections.key_by_section(armors),
    }
  }

  /// Returns the armour of `section`, or `None` for a section that is no outfit or helmet.
  pub fn get(&self, section: &str) -> Option<&ArmorDefinition> {
    self.armors.get(section)
  }

  /// Returns the section of every armour.
  pub fn list_sections(&self) -> impl Iterator<Item = &str> {
    self.armors.keys().map(String::as_str)
  }
}
