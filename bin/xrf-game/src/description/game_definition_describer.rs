use xrf_game_definition::{DefinitionFieldSchema, DefinitionKindSchema, DefinitionKinds};
use xrf_game_wire::{
  GameDefinitionKindDescription, GameDefinitionPartDescription, GameDefinitionVariantDescription,
  GameDefinitionVariantsDescription, GameFieldDescription,
};

use crate::description::game_definition_part::GameDefinitionPart;
use crate::description::game_field_describer::GameFieldDescriber;
use crate::description::game_ltx_schema_describer::GameLtxSchemaDescriber;

/// Describes kinds of definition from the schemas the game reads them by.
pub(crate) struct GameDefinitionDescriber;

impl GameDefinitionDescriber {
  /// Describes every one of `kinds`, by name.
  pub(crate) fn describe(kinds: &DefinitionKinds) -> Vec<GameDefinitionKindDescription> {
    let mut described: Vec<GameDefinitionKindDescription> = kinds
      .list()
      .iter()
      .map(Self::describe_kind)
      .chain(GameLtxSchemaDescriber::describe(kinds.get_schemas()))
      .collect();

    described.sort_by(|left, right| left.name.cmp(&right.name));

    described
  }

  fn describe_kind(kind: &DefinitionKindSchema) -> GameDefinitionKindDescription {
    let parts: Vec<GameDefinitionPart> = GameDefinitionPart::list(kind.schema);
    let describe_fields = |fields: &[DefinitionFieldSchema]| -> Vec<GameFieldDescription> {
      fields
        .iter()
        .map(|field| GameFieldDescriber::describe(field, &parts))
        .collect()
    };

    GameDefinitionKindDescription {
      name: String::from(kind.name),
      parts: parts
        .iter()
        .map(|part| GameDefinitionPartDescription {
          paths: part.paths.clone(),
          container: part.container,
          about: String::from(part.schema.help),
          fields: describe_fields(&part.schema.fields),
          variants: part
            .schema
            .variants
            .as_ref()
            .map(|variants| GameDefinitionVariantsDescription {
              field: String::from(variants.field),
              variants: variants
                .variants
                .iter()
                .map(|variant| GameDefinitionVariantDescription {
                  name: String::from(variant.name),
                  call: part.schema.describe_call(variant.name),
                  fields: describe_fields(&variant.schema.fields),
                })
                .collect(),
            }),
        })
        .collect(),
    }
  }
}
