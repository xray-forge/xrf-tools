use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionLoader;

use crate::definition::armor_definition::ArmorDefinition;
use crate::definition::bone_group_check::BoneGroupCheck;

/// Every outfit and helmet a game knows, read once with its definitions, by the section objects made of it name.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub struct ArmorDefinitions {
  armors: BTreeMap<String, ArmorDefinition>,
}

impl ArmorDefinitions {
  /// Reads every armour of `loader`, put under the sections `sections` says they are for.
  ///
  /// A plate over no bone is a failure, as is a bone under two plates.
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

  /// The armour of `section`; `None` for a section that is no outfit or helmet.
  pub fn get(&self, section: &str) -> Option<&ArmorDefinition> {
    self.armors.get(section)
  }

  /// Every armour's section.
  pub fn list_sections(&self) -> impl Iterator<Item = &str> {
    self.armors.keys().map(String::as_str)
  }
}
