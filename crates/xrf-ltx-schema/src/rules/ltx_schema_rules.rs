use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx::LtxValue;

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_lead::LtxSchemaLead;
use crate::value::ltx_schema_enum_value::LtxSchemaEnumValue;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Rules that a set of schemas keeps, whatever filled it.
pub struct LtxSchemaRules<'a> {
  schemas: &'a LtxSchemaSet,
  defects: Vec<LtxSchemaDefect>,
}

impl<'a> LtxSchemaRules<'a> {
  /// Returns every declaration of `schemas` that breaks a rule, each with the first rule it breaks.
  pub fn check(schemas: &LtxSchemaSet) -> Vec<LtxSchemaDefect> {
    let mut rules: LtxSchemaRules<'_> = LtxSchemaRules::new(schemas);

    rules.check_loops("is described by itself", LtxSchemaRules::list_value_leads);

    if rules.defects.is_empty() {
      rules.check_ending();

      return rules.defects;
    }

    // The other rules follow a value to its end, so they take the set without the values that have none.
    let mut ending: LtxSchemaSet = schemas.clone();

    for defect in &rules.defects {
      if let Some(schema) = ending.schemas.get_mut(&defect.schema) {
        schema.value = Some(LtxSchemaType::ANY);
      }
    }

    let mut rules: LtxSchemaRules<'_> = LtxSchemaRules {
      schemas: &ending,
      defects: rules.defects,
    };

    rules.check_ending();

    rules.defects
  }

  fn new(schemas: &'a LtxSchemaSet) -> Self {
    Self {
      schemas,
      defects: Vec::new(),
    }
  }

  /// Checks a set in which no value is described by itself.
  fn check_ending(&mut self) {
    let schemas: &'a LtxSchemaSet = self.schemas;

    for (name, schema) in schemas.iter() {
      self.check_schema(name, schema);
    }

    self.check_kinds();
    self.check_loops("joins the fields of its own schema again", |_, schema| {
      Self::list_mapping_leads(schema)
    });
    self.check_loops(
      "needs a part that needs itself, and so never ends: make it optional",
      Self::list_required_leads,
    );
  }

  fn refuse(&mut self, schema: &str, declaration: &str, message: impl Into<String>) {
    self.push(LtxSchemaDefect::new(schema, declaration, message));
  }

  /// Creates the defect of a `declaration` that names the schema `target`, which the set does not have.
  fn create_unresolved(&self, schema: &str, declaration: &str, target: &str) -> LtxSchemaDefect {
    let names = self.schemas.iter().map(|(name, _)| name);
    let message: String = LtxSchemaKeyword::describe_unknown("schema of these files", target, names);

    LtxSchemaDefect {
      is_unresolved: true,
      ..LtxSchemaDefect::new(schema, declaration, message)
    }
  }

  /// Keeps `defect` if it is the first of its declaration, or of a word there.
  fn push(&mut self, defect: LtxSchemaDefect) {
    if !self.defects.iter().any(|first| {
      first.schema == defect.schema && first.declaration == defect.declaration && first.word == defect.word
    }) {
      self.defects.push(defect);
    }
  }

  fn check_schema(&mut self, name: &str, schema: &LtxSchema) {
    if let Some(value) = &schema.value {
      let declaration: &str = LtxSchemaKeyword::Value.as_name();
      let is_alone: bool = schema.list_declared().next().is_none() && schema.kind.is_none();

      if !is_alone {
        self.refuse(
          name,
          declaration,
          "describes one value, which has neither fields nor a kind",
        );
      } else if let Some(target) = self.find_unresolved(value) {
        self.push(self.create_unresolved(name, declaration, target));
      } else if let Err(message) = self.check_type(value) {
        self.refuse(name, declaration, message);
      }
    }

    for (declaration, field) in schema.list_declared() {
      if let Some(target) = self.find_unresolved(&field.value) {
        self.push(self.create_unresolved(name, declaration, target));
      } else if !field.mapping.is_empty() && !schema.fields.contains_key(declaration) {
        self.refuse(
          name,
          declaration,
          "maps its words to schemas, which only a field with a name of its own does",
        );
      } else if let Err(message) = self.check_type(&field.value).and_then(|()| self.check_default(field)) {
        self.refuse(name, declaration, message);
      } else {
        self.check_mapping(name, declaration, field);
      }
    }
  }

  /// Checks that no two schemas govern one kind.
  fn check_kinds(&mut self) {
    let mut governed: BTreeMap<&str, &str> = BTreeMap::new();
    let schemas: &'a LtxSchemaSet = self.schemas;

    for (name, schema) in schemas.iter() {
      let Some(kind) = schema.kind.as_deref() else {
        continue;
      };

      match governed.get(kind) {
        Some(first) => self.refuse(
          name,
          LtxSchemaKeyword::Kind.as_name(),
          format!("'{kind}' is governed by ${first} already"),
        ),
        None => {
          governed.insert(kind, name);
        }
      }
    }
  }

  /// Checks that each type in `value` stands where such a value can be written.
  ///
  /// # Errors
  ///
  /// Returns the first reason it cannot be used.
  fn check_type(&self, value: &LtxSchemaType) -> Result<(), String> {
    for inner in value.list_inner() {
      self.check_type(inner)?;
    }

    match value {
      LtxSchemaType::Scalar { .. }
      | LtxSchemaType::Enum(_)
      | LtxSchemaType::Schema(_)
      | LtxSchemaType::Reference(_) => Ok(()),
      LtxSchemaType::AnyOf(types) => {
        if !types.iter().all(|value| self.is_text(value)) {
          Err(String::from("takes any of several types, each of which is one text"))
        } else if self
          .schemas
          .list_alternatives(value)
          .into_iter()
          .filter(|value| Self::is_name(value))
          .count()
          > 1
        {
          // One name could then be looked up in two places.
          Err(String::from("takes any of several types, of which one alone is a name"))
        } else {
          Ok(())
        }
      }
      LtxSchemaType::List { items, .. } if self.is_item(items) || self.is_part(items) => Ok(()),
      LtxSchemaType::List { .. } => Err(String::from(
        "is a list, whose items are each one text without commas, or a part",
      )),
      LtxSchemaType::Tuple(items) => {
        if items.iter().all(|item| self.is_item(&item.value)) {
          Ok(())
        } else {
          Err(String::from(
            "is a tuple, whose values are each one text without commas",
          ))
        }
      }
      LtxSchemaType::Map { keys, values } => {
        if keys.as_ref().is_some_and(|keys| !self.is_item(keys)) {
          Err(String::from("is a map, whose names are each one text without commas"))
        } else if !self.is_part(values) && !self.is_line(values) {
          Err(String::from(
            "is a map, whose values are each a part or stand on one line",
          ))
        } else {
          Ok(())
        }
      }
    }
  }

  /// Returns the first schema that `value` names and the set does not have.
  fn find_unresolved<'v>(&self, value: &'v LtxSchemaType) -> Option<&'v str> {
    match value {
      LtxSchemaType::Schema(name) | LtxSchemaType::Reference(name) if self.schemas.get(name).is_none() => Some(name),
      _ => value
        .list_inner()
        .into_iter()
        .find_map(|inner| self.find_unresolved(inner)),
    }
  }

  /// Checks that the field's default is a value of the field.
  fn check_default(&self, field: &LtxSchemaField) -> Result<(), String> {
    let LtxSchemaPresence::Default(text) = &field.presence else {
      return Ok(());
    };

    if !self.is_line(&field.value) {
      return Err(String::from(
        "has a default, which goes with a value and not with fields",
      ));
    }

    let is_list: bool = matches!(
      self.schemas.resolve(&field.value),
      LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_)
    );
    let texts: Vec<String> = if is_list {
      LtxValue::Text(text.clone())
        .to_items()
        .map_err(|error| error.to_string())?
        .iter()
        .map(ToString::to_string)
        .collect()
    } else {
      vec![text.clone()]
    };

    self
      .schemas
      .check_texts(&field.value, &texts)
      .into_iter()
      .collect::<Result<Vec<_>, String>>()
      .map(drop)
      .map_err(|message| format!("its default {message}"))
  }

  /// Checks that each word of the mapping of `field` is one of the field's own, and leads to a schema with fields.
  fn check_mapping(&mut self, schema: &str, declaration: &str, field: &LtxSchemaField) {
    let values: Vec<&LtxSchemaEnumValue> = self.schemas.list_enum_values(&field.value);

    for (word, target) in &field.mapping {
      let defect: LtxSchemaDefect = if !values.iter().any(|value| value.name == *word) {
        LtxSchemaDefect::new(schema, declaration, format!("'{word}' is no word of the field"))
      } else {
        match self.schemas.get(target) {
          None => self.create_unresolved(schema, declaration, target),
          Some(joined) if joined.value.is_some() => LtxSchemaDefect::new(
            schema,
            declaration,
            format!("maps to ${target}, which describes one value and has no fields"),
          ),
          Some(_) => continue,
        }
      };

      self.push(LtxSchemaDefect {
        word: Some(word.clone()),
        ..defect
      });
    }
  }

  /// Returns whether a `value` is one text. A name of no schema passes, since it is reported itself.
  fn is_text(&self, value: &LtxSchemaType) -> bool {
    match self.schemas.resolve(value) {
      LtxSchemaType::Scalar { .. } | LtxSchemaType::Enum(_) | LtxSchemaType::Reference(_) | LtxSchemaType::AnyOf(_) => {
        true
      }
      LtxSchemaType::Schema(name) => self.schemas.get(name).is_none(),
      LtxSchemaType::List { .. } | LtxSchemaType::Tuple(_) | LtxSchemaType::Map { .. } => false,
    }
  }

  /// Returns whether a `value` is one text that a comma may follow.
  fn is_item(&self, value: &LtxSchemaType) -> bool {
    self.is_text(value) && !self.schemas.is_split(value)
  }

  /// Returns whether a `value` is written on one line.
  fn is_line(&self, value: &LtxSchemaType) -> bool {
    match self.schemas.resolve(value) {
      LtxSchemaType::List { items, .. } => !self.is_part(items),
      LtxSchemaType::Tuple(_) => true,
      value => self.is_text(value),
    }
  }

  fn is_part(&self, value: &LtxSchemaType) -> bool {
    matches!(self.schemas.resolve(value), LtxSchemaType::Schema(_))
  }

  /// Returns whether a `value`, which is no union, names something that is looked up.
  fn is_name(value: &LtxSchemaType) -> bool {
    matches!(
      value,
      LtxSchemaType::Reference(_)
        | LtxSchemaType::Scalar {
          scalar: LtxSchemaScalar::Section,
          ..
        }
    )
  }

  /// Refuses each declaration whose lead, followed by those of `list_leads` alone, returns to its own schema.
  fn check_loops(
    &mut self,
    message: &str,
    list_leads: impl Fn(&'a LtxSchemaSet, &'a LtxSchema) -> Vec<LtxSchemaLead<'a>>,
  ) {
    let schemas: &'a LtxSchemaSet = self.schemas;
    let leads: BTreeMap<&str, Vec<LtxSchemaLead<'_>>> = schemas
      .iter()
      .map(|(name, schema)| (name, list_leads(schemas, schema)))
      .collect();

    for (name, led) in &leads {
      for lead in led {
        if Self::is_leading_to(&leads, lead.target, name) {
          self.push(LtxSchemaDefect {
            word: lead.word.map(String::from),
            ..LtxSchemaDefect::new(name, lead.declaration, message)
          });
        }
      }
    }
  }

  /// Returns whether the schema `from` is `to`, or leads there.
  fn is_leading_to(leads: &BTreeMap<&str, Vec<LtxSchemaLead<'_>>>, from: &str, to: &str) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = vec![from];

    while let Some(name) = open.pop() {
      if name == to {
        return true;
      }

      if seen.insert(name) {
        open.extend(leads.get(name).into_iter().flatten().map(|lead| lead.target));
      }
    }

    false
  }

  /// Returns the schemas of one value that the value of `schema` names.
  fn list_value_leads(schemas: &'a LtxSchemaSet, schema: &'a LtxSchema) -> Vec<LtxSchemaLead<'a>> {
    let mut leads: Vec<LtxSchemaLead<'_>> = Vec::new();
    let mut open: Vec<&LtxSchemaType> = schema.value.iter().collect();

    while let Some(value) = open.pop() {
      if let LtxSchemaType::Schema(name) = value
        && schemas.get(name).is_some_and(|named| named.value.is_some())
      {
        leads.push(LtxSchemaLead {
          declaration: LtxSchemaKeyword::Value.as_name(),
          word: None,
          target: name,
        });
      }

      open.extend(value.list_inner());
    }

    leads
  }

  /// Returns the schemas that some word of `schema` joins to it.
  fn list_mapping_leads(schema: &'a LtxSchema) -> Vec<LtxSchemaLead<'a>> {
    schema
      .fields
      .iter()
      .flat_map(|(declaration, field)| {
        field.mapping.iter().map(move |(word, target)| LtxSchemaLead {
          declaration,
          word: Some(word),
          target,
        })
      })
      .collect()
  }

  /// Returns the schemas that no value of `schema` is without: those of its required parts, and those its defaults join.
  fn list_required_leads(schemas: &'a LtxSchemaSet, schema: &'a LtxSchema) -> Vec<LtxSchemaLead<'a>> {
    schema
      .fields
      .iter()
      .filter_map(|(declaration, field)| {
        let target: &String = match &field.presence {
          LtxSchemaPresence::Required => {
            let part: &LtxSchemaType = match schemas.resolve(&field.value) {
              LtxSchemaType::List { items: part, .. } | LtxSchemaType::Map { values: part, .. } => part,
              value => value,
            };

            match schemas.resolve(part) {
              LtxSchemaType::Schema(name) => name,
              _ => return None,
            }
          }
          LtxSchemaPresence::Default(word) => field.mapping.get(word)?,
          LtxSchemaPresence::Optional => return None,
        };

        Some(LtxSchemaLead {
          declaration,
          word: None,
          target,
        })
      })
      .collect()
  }
}
