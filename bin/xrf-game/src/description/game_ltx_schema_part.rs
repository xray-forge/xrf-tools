use xrf_game_wire::GamePartContainer;
use xrf_ltx_schema::{LtxSchema, LtxSchemaSet, LtxSchemaType};

/// Part of a kind of definition that LTX schemas describe, listed once even when several fields hold it.
pub(crate) struct GameLtxSchemaPart<'a> {
  /// Name of its schema.
  pub(crate) name: &'a str,
  pub(crate) schema: &'a LtxSchema,
  /// Paths of the fields holding the part, the first naming it; one empty path for the definition itself.
  pub(crate) paths: Vec<String>,
  /// Container in which the field of the first path holds it.
  pub(crate) container: GamePartContainer,
}

impl<'a> GameLtxSchemaPart<'a> {
  /// Lists the parts of the definitions that the schema `name` governs, itself first, each before the parts it holds.
  /// A part without a schema in `schemas` is left out.
  pub(crate) fn list(schemas: &'a LtxSchemaSet, name: &'a str) -> Vec<Self> {
    let mut parts: Vec<Self> = Vec::new();

    Self::collect(schemas, name, String::new(), GamePartContainer::Single, &mut parts);

    parts
  }

  /// Returns the first path of the part of `parts` that has the schema `name`.
  pub(crate) fn find_path(parts: &[Self], name: &str) -> String {
    parts
      .iter()
      .find(|part| part.name == name)
      .and_then(|part| part.paths.first())
      .cloned()
      .unwrap_or_default()
  }

  fn collect(
    schemas: &'a LtxSchemaSet,
    name: &'a str,
    path: String,
    container: GamePartContainer,
    parts: &mut Vec<Self>,
  ) {
    if let Some(part) = parts.iter_mut().find(|part| part.name == name) {
      part.paths.push(path);

      return;
    }

    let Some(schema) = schemas.get(name) else {
      return;
    };
    let prefix: String = match container {
      GamePartContainer::Single if path.is_empty() => String::new(),
      GamePartContainer::Single => format!("{path}."),
      GamePartContainer::List => format!("{path}.1."),
      GamePartContainer::Map => format!("{path}.name."),
    };

    parts.push(Self {
      name,
      schema,
      paths: vec![path],
      container,
    });

    for (field, declared) in &schema.fields {
      let (held, container): (&LtxSchemaType, GamePartContainer) = match &declared.value {
        LtxSchemaType::List { items, .. } => (items, GamePartContainer::List),
        LtxSchemaType::Map { values, .. } => (values, GamePartContainer::Map),
        value => (value, GamePartContainer::Single),
      };

      if let LtxSchemaType::Schema(part) = held {
        Self::collect(schemas, part, format!("{prefix}{field}"), container, parts);
      }
    }
  }
}
