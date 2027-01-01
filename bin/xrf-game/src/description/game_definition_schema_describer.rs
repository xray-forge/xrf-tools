use xrf_collections::BTreeMap;
use xrf_game_definition::{
  DefinitionBounds, DefinitionChoiceValue, DefinitionFieldSchema, DefinitionKindSchema, DefinitionNumberType,
  DefinitionPresence, DefinitionSchema, DefinitionShape, DefinitionValueType, DefinitionVariant,
};
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};

use crate::description::game_definition_schema_part::GameDefinitionSchemaPart;

/// Describes kinds of definition as LTX schemas, from the types the game reads them into.
pub(crate) struct GameDefinitionSchemaDescriber;

impl GameDefinitionSchemaDescriber {
  /// Returns the schemas of `kind`: that of its definitions, of each part, and of each variant that has fields.
  pub(crate) fn describe(kind: &DefinitionKindSchema) -> LtxSchemaSet {
    let parts: Vec<GameDefinitionSchemaPart> = GameDefinitionSchemaPart::list(kind);
    let mut schemas: LtxSchemaSet = LtxSchemaSet::default();

    for GameDefinitionSchemaPart { schema, name } in &parts {
      let mut described: LtxSchema = Self::describe_part(schema, &parts);

      if name == kind.name {
        described.kind = Some(String::from(kind.name));
        described.built_in = kind.built_in.iter().copied().map(String::from).collect();
      }

      if let Some(variants) = &schema.variants {
        described.call = variants.is_call.then(|| String::from(variants.field));

        let mut mapping: BTreeMap<String, String> = BTreeMap::new();

        // A word that adds no fields needs no schema.
        for DefinitionVariant { name: word, schema } in
          variants.variants.iter().filter(|it| !it.schema.fields.is_empty())
        {
          let joined: String = format!("{name}.{word}");

          schemas.insert(&joined, Self::describe_part(schema, &parts));
          mapping.insert(String::from(*word), joined);
        }

        if let Some(field) = described.fields.get_mut(variants.field) {
          field.mapping = mapping;
        }
      }

      schemas.insert(name, described);
    }

    schemas
  }

  fn describe_part(schema: &DefinitionSchema, parts: &[GameDefinitionSchemaPart]) -> LtxSchema {
    LtxSchema {
      description: String::from(schema.help),
      fields: schema
        .fields
        .iter()
        .map(|field| (String::from(field.name), Self::describe_field(field, parts)))
        .collect(),
      ..LtxSchema::default()
    }
  }

  fn describe_field(field: &DefinitionFieldSchema, parts: &[GameDefinitionSchemaPart]) -> LtxSchemaField {
    let describe_part =
      |part: &'static DefinitionSchema| LtxSchemaType::Schema(GameDefinitionSchemaPart::find_name(parts, part));
    let create_list = |items: LtxSchemaType| LtxSchemaType::List {
      items: Box::new(items),
      min_items: None,
      max_items: None,
    };
    let create_map = |keys: Option<LtxSchemaType>, values: LtxSchemaType| LtxSchemaType::Map {
      keys: keys.map(Box::new),
      values: Box::new(values),
    };
    let (value, words): (LtxSchemaType, &[DefinitionChoiceValue]) = match field.shape {
      DefinitionShape::Value(value) => (Self::describe_value(value, field), value.get_choices()),
      DefinitionShape::List(value) => (create_list(Self::describe_value(value, field)), value.get_choices()),
      DefinitionShape::Part(part) => (describe_part(part()), &[]),
      DefinitionShape::Records(part) => (create_list(describe_part(part())), &[]),
      DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part) => (create_map(None, describe_part(part())), &[]),
      DefinitionShape::NamedValues(value) => (
        create_map(None, Self::describe_value(value, field)),
        value.get_choices(),
      ),
      DefinitionShape::ReferenceValues { kind, value } => (
        create_map(
          Some(LtxSchemaType::Reference(String::from(kind))),
          Self::describe_value(value, field),
        ),
        value.get_choices(),
      ),
    };

    LtxSchemaField {
      description: String::from(field.help),
      enum_descriptions: words
        .iter()
        .map(|word| (String::from(word.name), String::from(word.help)))
        .collect(),
      ..LtxSchemaField::new(value, Self::describe_presence(field))
    }
  }

  fn describe_presence(field: &DefinitionFieldSchema) -> LtxSchemaPresence {
    match (field.presence, field.shape) {
      // A schema holds a vector as a list, whose commas a record would split.
      (DefinitionPresence::Default(text), DefinitionShape::Value(DefinitionValueType::Vector)) => {
        LtxSchemaPresence::Default(LtxValue::List(
          text
            .split(',')
            .map(|number| LtxValue::Text(String::from(number.trim())))
            .collect(),
        ))
      }
      (DefinitionPresence::Default(text), _) => LtxSchemaPresence::Default(LtxValue::Text(String::from(text))),
      _ if field.is_required() => LtxSchemaPresence::Required,
      _ => LtxSchemaPresence::Optional,
    }
  }

  /// Describes one `value` of `field`, which gives the bounds and the unit of its numbers.
  fn describe_value(value: DefinitionValueType, field: &DefinitionFieldSchema) -> LtxSchemaType {
    let create_number = |scalar: LtxSchemaScalar, bounds: DefinitionBounds| LtxSchemaType::Scalar {
      scalar,
      bounds: LtxSchemaBounds {
        min: bounds.min,
        max: bounds.max,
      },
      unit: field.unit.map(String::from),
    };
    let create_words =
      |words: &[DefinitionChoiceValue]| LtxSchemaType::Enum(words.iter().map(|word| String::from(word.name)).collect());

    match value {
      DefinitionValueType::Number(number) => create_number(Self::get_scalar(number), field.bounds),
      DefinitionValueType::Vector => create_number(LtxSchemaScalar::Vector, field.bounds),
      DefinitionValueType::Flag => LtxSchemaType::scalar(LtxSchemaScalar::Bool),
      DefinitionValueType::Text => LtxSchemaType::scalar(LtxSchemaScalar::String),
      DefinitionValueType::Choice(words) => create_words(words),
      DefinitionValueType::OpenChoice(words) => LtxSchemaType::AnyOf(vec![
        create_words(words),
        LtxSchemaType::scalar(LtxSchemaScalar::String),
      ]),
      DefinitionValueType::NumberOrChoice {
        number,
        bounds,
        choices,
      } => LtxSchemaType::AnyOf(vec![
        create_number(Self::get_scalar(number), bounds),
        create_words(choices),
      ]),
      DefinitionValueType::Reference(kind) => LtxSchemaType::Reference(String::from(kind)),
      DefinitionValueType::Condition => LtxSchemaType::scalar(LtxSchemaScalar::Condition),
      DefinitionValueType::Entity => LtxSchemaType::scalar(LtxSchemaScalar::EntityExpression),
    }
  }

  fn get_scalar(number: DefinitionNumberType) -> LtxSchemaScalar {
    match number {
      DefinitionNumberType::F32 => LtxSchemaScalar::F32,
      DefinitionNumberType::U8 => LtxSchemaScalar::U8,
      DefinitionNumberType::U16 => LtxSchemaScalar::U16,
      DefinitionNumberType::U32 => LtxSchemaScalar::U32,
      DefinitionNumberType::I8 => LtxSchemaScalar::I8,
      DefinitionNumberType::I32 => LtxSchemaScalar::I32,
    }
  }
}
