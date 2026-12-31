use std::ptr;

use xrf_game_definition::{DefinitionSchema, DefinitionShape};
use xrf_game_wire::GamePartContainer;

/// Part of a kind of definition, which the description lists once even when several fields hold it.
pub(crate) struct GameDefinitionPart {
  pub(crate) schema: &'static DefinitionSchema,
  /// Paths of the fields holding the part, the first naming it; one empty path for the definition itself.
  pub(crate) paths: Vec<String>,
  /// Container in which the field of the first path holds it.
  pub(crate) container: GamePartContainer,
}

impl GameDefinitionPart {
  /// Lists the parts of `schema`, itself first, in field order and each before the parts it holds.
  pub(crate) fn list(schema: &'static DefinitionSchema) -> Vec<Self> {
    let mut parts: Vec<Self> = Vec::new();

    Self::collect(schema, String::new(), GamePartContainer::Single, &mut parts);

    parts
  }

  /// Returns the name of the part of `parts` that is `schema`: its first path.
  pub(crate) fn find_name(parts: &[Self], schema: &'static DefinitionSchema) -> String {
    parts
      .iter()
      .find(|part| ptr::eq(part.schema, schema))
      .and_then(|part| part.paths.first())
      .cloned()
      .unwrap_or_default()
  }

  fn collect(schema: &'static DefinitionSchema, path: String, container: GamePartContainer, parts: &mut Vec<Self>) {
    if let Some(part) = parts.iter_mut().find(|part| ptr::eq(part.schema, schema)) {
      part.paths.push(path);

      return;
    }

    let prefix: String = match container {
      GamePartContainer::Single if path.is_empty() => String::new(),
      GamePartContainer::Single => format!("{path}."),
      GamePartContainer::List => format!("{path}.1."),
      GamePartContainer::Map => format!("{path}.name."),
    };

    parts.push(Self {
      schema,
      paths: vec![path],
      container,
    });

    for field in &schema.fields {
      let path: String = format!("{prefix}{}", field.name);

      match field.shape {
        DefinitionShape::Value(_)
        | DefinitionShape::List(_)
        | DefinitionShape::NamedValues(_)
        | DefinitionShape::ReferenceValues { .. } => {}
        DefinitionShape::Part(part) => Self::collect(part(), path, GamePartContainer::Single, parts),
        DefinitionShape::Records(record) => Self::collect(record(), path, GamePartContainer::List, parts),
        DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part) => {
          Self::collect(part(), path, GamePartContainer::Map, parts);
        }
      }
    }
  }
}
