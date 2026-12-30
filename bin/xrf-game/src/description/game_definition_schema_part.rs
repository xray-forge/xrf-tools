use std::ptr;

use xrf_game_definition::{DefinitionKindSchema, DefinitionSchema};

/// Part of a kind of definition, which gets one LTX schema however many fields hold it.
pub(crate) struct GameDefinitionSchemaPart {
  pub(crate) schema: &'static DefinitionSchema,
  /// Name of its LTX schema, without the `$`.
  pub(crate) name: String,
}

impl GameDefinitionSchemaPart {
  /// Lists the parts of `kind`, the definition itself first and each other after one that holds it.
  ///
  /// The definition is named after its kind, a part after the field that holds it (`weapon.fire`), and a part that
  /// several fields hold after its Rust type (`weapon.addon_slot`).
  pub(crate) fn list(kind: &DefinitionKindSchema) -> Vec<Self> {
    let shared: Vec<&'static DefinitionSchema> = Self::list_shared(kind.schema);
    let mut parts: Vec<Self> = vec![Self {
      schema: kind.schema,
      name: String::from(kind.name),
    }];
    let mut index: usize = 0;

    while let Some(Self { schema, name }) = parts.get(index) {
      let holder: String = name.clone();

      for (path, schema) in Self::list_held(schema) {
        if parts.iter().any(|part| ptr::eq(part.schema, schema)) {
          continue;
        }

        let name: String = if shared.iter().any(|it| ptr::eq(*it, schema)) {
          format!("{}.{}", kind.name, Self::format_type_name(kind.name, schema.name))
        } else {
          format!("{holder}.{path}")
        };

        parts.push(Self { schema, name });
      }

      index += 1;
    }

    parts
  }

  /// Returns the name of the LTX schema of the part of `parts` that is `schema`.
  pub(crate) fn find_name(parts: &[Self], schema: &'static DefinitionSchema) -> String {
    parts
      .iter()
      .find(|part| ptr::eq(part.schema, schema))
      .map(|part| part.name.clone())
      .unwrap_or_default()
  }

  /// Returns the parts below `schema` that more than one field holds.
  fn list_shared(schema: &'static DefinitionSchema) -> Vec<&'static DefinitionSchema> {
    let mut found: Vec<&'static DefinitionSchema> = vec![schema];
    let mut shared: Vec<&'static DefinitionSchema> = Vec::new();
    let mut index: usize = 0;

    while let Some(holder) = found.get(index).copied() {
      for (_, schema) in Self::list_held(holder) {
        if found.iter().any(|it| ptr::eq(*it, schema)) {
          shared.push(schema);
        } else {
          found.push(schema);
        }
      }

      index += 1;
    }

    shared
  }

  /// Returns each part that a field of `schema` holds, with the field's name, after its word for a variant's field.
  fn list_held(schema: &'static DefinitionSchema) -> Vec<(String, &'static DefinitionSchema)> {
    let own = schema.fields.iter().map(|field| (String::from(field.name), field));
    let joined = schema
      .variants
      .iter()
      .flat_map(|variants| &variants.variants)
      .flat_map(|variant| {
        variant
          .schema
          .fields
          .iter()
          .map(|field| (format!("{}.{}", variant.name, field.name), field))
      });

    own
      .chain(joined)
      .filter_map(|(path, field)| Some((path, field.shape.get_part()?)))
      .collect()
  }

  /// Returns the name of a Rust type without what its schema's name says already: `addon_slot` for the kind `weapon`
  /// and the type `weapon_addon_slot_definition`.
  fn format_type_name<'a>(kind: &str, name: &'a str) -> &'a str {
    let name: &str = name.strip_suffix("_definition").unwrap_or(name);

    name
      .strip_prefix(kind)
      .and_then(|name| name.strip_prefix('_'))
      .unwrap_or(name)
  }
}
