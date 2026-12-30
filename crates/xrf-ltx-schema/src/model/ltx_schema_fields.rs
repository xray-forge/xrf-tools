use xrf_ltx::LtxValue;

use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Fields that one written part may have: those of its schema, and of each schema that the words written there join to
/// it.
#[derive(Clone, Debug)]
pub struct LtxSchemaFields<'a> {
  /// The part's own schema first, and each joined one after the schema that joins it.
  schemas: Vec<&'a LtxSchema>,
  is_unpicked: bool,
}

impl<'a> LtxSchemaFields<'a> {
  /// Joins to `schema` those of `schemas` that the words found by `find_word` pick, as
  /// [`LtxSchemaSet::join_fields`] describes.
  pub(crate) fn join<'w>(
    schemas: &'a LtxSchemaSet,
    schema: &'a LtxSchema,
    find_word: impl Fn(&str) -> Option<&'w str>,
  ) -> Self {
    let mut fields: Self = Self {
      schemas: vec![schema],
      is_unpicked: false,
    };
    let mut index: usize = 0;

    while let Some(schema) = fields.schemas.get(index).copied() {
      for (name, field) in &schema.fields {
        // A nearer schema's field stands in place of this one, with its words.
        if !field.mapping.is_empty() && !Self::is_declared(&fields.schemas[..index], name) {
          fields.pick(schemas, field, find_word(name));
        }
      }

      index += 1;
    }

    fields
  }

  /// Returns what describes the field `name`: a declaration of its own, else a pattern, else `*`, each looked for in
  /// every schema before the next. Of several `*`, one that allows anything wins.
  pub fn find(&self, name: &str) -> Option<&'a LtxSchemaField> {
    self
      .schemas
      .iter()
      .find_map(|schema| schema.fields.get(name))
      .or_else(|| self.schemas.iter().find_map(|schema| schema.find_pattern(name)))
      .or_else(|| {
        let rests = || self.schemas.iter().filter_map(|schema| schema.rest.as_ref());

        // That one may stand for fields that a mistake in a schema hides.
        rests()
          .find(|rest| rest.value == LtxSchemaType::ANY)
          .or_else(|| rests().next())
      })
  }

  /// Returns the fields declared by name, those of the part's own schema first, and the nearest schema's of two that
  /// share a name.
  pub fn iter(&self) -> impl Iterator<Item = (&'a str, &'a LtxSchemaField)> {
    self.schemas.iter().enumerate().flat_map(move |(index, schema)| {
      schema
        .fields
        .iter()
        .filter(move |(name, _)| !Self::is_declared(&self.schemas[..index], name))
        .map(|(name, field)| (name.as_str(), field))
    })
  }

  /// Returns whether a field declared by name is `name`.
  pub fn is_named(&self, name: &str) -> bool {
    Self::is_declared(&self.schemas, name)
  }

  /// Returns whether a field that picks further ones lacks a word it needs, or holds none of its own, so a field that
  /// nothing here describes may be one of those.
  pub fn is_unpicked(&self) -> bool {
    self.is_unpicked
  }

  /// Returns whether one of `schemas` declares a field by the name `name`.
  fn is_declared(schemas: &[&LtxSchema], name: &str) -> bool {
    schemas.iter().any(|schema| schema.fields.contains_key(name))
  }

  /// Joins the schema that `field` maps to the `written` word, or to its default when nothing is written.
  fn pick(&mut self, schemas: &'a LtxSchemaSet, field: &'a LtxSchemaField, written: Option<&str>) {
    let word: &str = match (written, &field.presence) {
      (Some(word), _) => word,
      (None, LtxSchemaPresence::Default(LtxValue::Text(word))) => word,
      // A list is no word, which leaves the fields unpicked.
      (None, LtxSchemaPresence::Default(_)) => "",
      (None, presence) => {
        self.is_unpicked |= *presence == LtxSchemaPresence::Required;

        return;
      }
    };

    // A union may accept an empty text, which is still no word.
    self.is_unpicked |= word.is_empty() || schemas.check_text(&field.value, word).is_err();

    // Several words may join one schema.
    if let Some(target) = field.mapping.get(word).and_then(|target| schemas.get(target))
      && !self.schemas.iter().any(|schema| std::ptr::eq(*schema, target))
    {
      self.schemas.push(target);
    }
  }
}
