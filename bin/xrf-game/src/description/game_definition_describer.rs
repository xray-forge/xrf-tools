use xrf_game_definition::DefinitionKindSchema;
use xrf_game_wire::{GameDefinitionKindDescription, GameDefinitionPartDescription};

use crate::description::game_definition_part::GameDefinitionPart;
use crate::description::game_field_describer::GameFieldDescriber;

/// Describes kinds of definition from the schemas the game reads them by.
pub(crate) struct GameDefinitionDescriber;

impl GameDefinitionDescriber {
  pub(crate) fn describe(kinds: &[DefinitionKindSchema]) -> Vec<GameDefinitionKindDescription> {
    kinds.iter().map(Self::describe_kind).collect()
  }

  fn describe_kind(kind: &DefinitionKindSchema) -> GameDefinitionKindDescription {
    let parts: Vec<GameDefinitionPart> = GameDefinitionPart::list(kind.schema);

    GameDefinitionKindDescription {
      name: String::from(kind.name),
      parts: parts
        .iter()
        .map(|part| GameDefinitionPartDescription {
          paths: part.paths.clone(),
          is_record: part.is_record,
          about: String::from(part.schema.help),
          fields: part
            .schema
            .fields
            .iter()
            .map(|field| GameFieldDescriber::describe(field, &parts))
            .collect(),
        })
        .collect(),
    }
  }
}
