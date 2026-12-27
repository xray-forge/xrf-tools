use std::ptr;

use xrf_game_definition::{DefinitionSchema, DefinitionShape};

/// Part of a kind of definition, which the description lists once even when several fields hold it.
pub(crate) struct GameDefinitionPart {
  pub(crate) schema: &'static DefinitionSchema,
  /// Paths of the fields holding the part, the first naming it; one empty path for the definition itself.
  pub(crate) paths: Vec<String>,
  /// Whether the first path is a list, whose records are the part.
  pub(crate) is_record: bool,
}

impl GameDefinitionPart {
  /// Lists the parts of `schema`, itself first, in field order and each before the parts it holds.
  pub(crate) fn list(schema: &'static DefinitionSchema) -> Vec<Self> {
    let mut parts: Vec<Self> = Vec::new();

    Self::collect(schema, String::new(), false, &mut parts);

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

  fn collect(schema: &'static DefinitionSchema, path: String, is_record: bool, parts: &mut Vec<Self>) {
    if let Some(part) = parts.iter_mut().find(|part| ptr::eq(part.schema, schema)) {
      part.paths.push(path);

      return;
    }

    let prefix: String = match (path.is_empty(), is_record) {
      (true, _) => String::new(),
      (false, false) => format!("{path}."),
      (false, true) => format!("{path}.1."),
    };

    parts.push(Self {
      schema,
      paths: vec![path],
      is_record,
    });

    for field in &schema.fields {
      let path: String = format!("{prefix}{}", field.name);

      match field.shape {
        DefinitionShape::Value(_) | DefinitionShape::List(_) => {}
        DefinitionShape::Part(part) => Self::collect(part(), path, false, parts),
        DefinitionShape::Records(record) => Self::collect(record(), path, true, parts),
      }
    }
  }
}
