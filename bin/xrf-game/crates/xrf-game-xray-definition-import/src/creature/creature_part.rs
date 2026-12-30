use xray_spawn::AlifeClass;
use xrf_game_definition::WrittenDefinition;

use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definitions::SharedDefinitions;
use crate::import::config_section::ConfigSection;

/// Reader of a part from a creature's name, section and class; `None` for a creature without the part.
pub(crate) type CreaturePartReader<'s> =
  Box<dyn Fn(&mut CreatureSections<'_>, &str, ConfigSection<'_>, &AlifeClass) -> Option<WrittenDefinition> + 's>;

/// Part of a creature or of its entity, whose definition those with an equal part share.
pub(crate) struct CreaturePart<'s> {
  /// Field that names the part.
  pub(crate) field: &'static str,
  /// Whether the entity names the part, and not the creature.
  pub(crate) is_of_entity: bool,
  /// File for the part's definitions.
  pub(crate) path: &'static str,
  pub(crate) read: CreaturePartReader<'s>,
  pub(crate) definitions: SharedDefinitions,
}

impl<'s> CreaturePart<'s> {
  /// Creates a part that the creature names.
  pub(crate) fn of_creature(
    field: &'static str,
    path: &'static str,
    read: impl Fn(&mut CreatureSections<'_>, &str, ConfigSection<'_>, &AlifeClass) -> Option<WrittenDefinition> + 's,
  ) -> Self {
    Self {
      field,
      is_of_entity: false,
      path,
      read: Box::new(read),
      definitions: SharedDefinitions::default(),
    }
  }

  /// Creates a part that the creature's entity names.
  pub(crate) fn of_entity(
    field: &'static str,
    path: &'static str,
    read: impl Fn(&mut CreatureSections<'_>, &str, ConfigSection<'_>, &AlifeClass) -> Option<WrittenDefinition> + 's,
  ) -> Self {
    Self {
      is_of_entity: true,
      ..Self::of_creature(field, path, read)
    }
  }
}
