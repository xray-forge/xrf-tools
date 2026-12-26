use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::DefinitionLoader;

use crate::definition::armor_definition::ArmorDefinition;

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
      let mut covered: BTreeSet<String> = BTreeSet::new();

      for (index, plate) in armor.bullets.plates.iter().enumerate() {
        let field: String = format!("bullets.plates.{}.bones", index + 1);

        if plate.bones.is_empty() {
          loader.push_failure::<ArmorDefinition>(name, &field, "is missing, so the plate covers nothing");
        }

        for bone in &plate.bones {
          if !covered.insert(bone.to_ascii_lowercase()) {
            loader.push_failure::<ArmorDefinition>(
              name,
              &field,
              format!("covers '{bone}' again, which has its armour"),
            );
          }
        }
      }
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
