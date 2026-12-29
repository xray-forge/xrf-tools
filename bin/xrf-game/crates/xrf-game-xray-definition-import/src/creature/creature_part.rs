use xray_spawn::AlifeClass;
use xrf_game_definition::WrittenDefinition;

use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definitions::SharedDefinitions;
use crate::import::config_section::ConfigSection;

/// Reader of a part from a creature's name, section and class; `None` for a creature without the part.
pub(crate) type CreaturePartReader =
  fn(&mut CreatureSections<'_>, &str, ConfigSection<'_>, &AlifeClass) -> Option<WrittenDefinition>;

/// Part of a creature or of its entity, whose definition those with an equal part share.
#[derive(Debug)]
pub(crate) struct CreaturePart {
  /// Field that names the part.
  pub(crate) field: &'static str,
  /// Whether the entity names the part, and not the creature.
  pub(crate) is_of_entity: bool,
  /// File for the part's definitions.
  pub(crate) path: &'static str,
  pub(crate) read: CreaturePartReader,
  pub(crate) definitions: SharedDefinitions,
}
