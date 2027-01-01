use xrf_collections::{BTreeMap, BTreeSet};
use xrf_ltx::LtxValue;

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_lead::LtxSchemaLead;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Rules that a set of schemas keeps, whatever filled it.
pub struct LtxSchemaRules<'a> {
  pub(crate) schemas: &'a LtxSchemaSet,
  pub(crate) defects: Vec<LtxSchemaDefect>,
}

impl<'a> LtxSchemaRules<'a> {
  /// Reason that bounds or a unit are refused.
  pub(crate) const NO_NUMBER: &'static str = "has bounds or a unit, which go with a type of number";

  /// Characters that mean something in a schema file, so no field's own name has them. `$` is not one, since X-Ray
  /// names fields such as `$spawn`.
  const MARKS: [char; 10] = ['"', '?', '*', '[', ']', '{', '}', '.', '=', ';'];

  /// Returns every declaration of `schemas` that breaks a rule, each with the first rule it breaks.
  pub fn check(schemas: &LtxSchemaSet) -> Vec<LtxSchemaDefect> {
    let (checked, defects): (LtxSchemaSet, Vec<LtxSchemaDefect>) = Self::check_values(schemas);
    let mut rules: LtxSchemaRules<'_> = LtxSchemaRules {
      schemas: &checked,
      defects,
    };

    rules.check_fields();

    rules.defects
  }

  /// Checks that a file can write `name` as the name of one field.
  ///
  /// # Errors
  ///
  /// Returns the reason it cannot.
  pub(crate) fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.starts_with('@') || name.contains(Self::MARKS) || name.trim() != name {
      Err(format!(
        "'{name}' is no field name: '?' and '[]' go with its type, and a regular expression stands in quotes"
      ))
    } else {
      Ok(())
    }
  }

  /// Checks every declaration of a field, and what the schemas are to each other.
  fn check_fields(&mut self) {
    let schemas: &'a LtxSchemaSet = self.schemas;

    for (name, schema) in schemas.iter() {
      let mut declared: BTreeSet<&str> = BTreeSet::new();

      for (declaration, field) in schema.list_declared() {
        if let Some(target) = self.find_unresolved(&field.value) {
          self.push(self.create_unresolved(name, declaration, target));

          continue;
        }

        let checked: Result<(), String> = if !declared.insert(declaration) {
          Err(String::from("is declared already"))
        } else if schema.fields.contains_key(declaration) {
          Self::check_name(declaration)
        } else {
          Self::check_unnamed(declaration, field)
        };

        match checked.and_then(|()| self.check_type(&field.value)).and_then(|()| {
          if self.is_unknown(&field.value) {
            Ok(())
          } else {
            self.check_default(field)
          }
        }) {
          Ok(()) => self.check_words(name, declaration, field),
          Err(message) => self.refuse(name, declaration, message),
        }
      }
    }

    self.check_kinds();
    self.check_built_in();
    self.check_calls();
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
  pub(crate) fn create_unresolved(&self, schema: &str, declaration: &str, target: &str) -> LtxSchemaDefect {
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

  /// Returns whether the one value of the schema `name` is refused.
  fn is_refused(&self, name: &str) -> bool {
    self
      .defects
      .iter()
      .any(|defect| defect.schema == name && defect.declaration == LtxSchemaKeyword::Value.as_name())
  }

  /// Checks what a pattern or `*` says besides its type.
  fn check_unnamed(declaration: &str, field: &LtxSchemaField) -> Result<(), String> {
    if !field.mapping.is_empty() {
      Err(String::from(
        "maps its words to schemas, which only a field with a name of its own does",
      ))
    } else if field.presence != LtxSchemaPresence::Optional {
      Err(String::from(
        "describes what is written, so it is neither required nor has a default",
      ))
    } else if declaration.matches('"').count() > 2 {
      Err(String::from(
        "is a regular expression, which stands in quotes and has none",
      ))
    } else if declaration == LtxSchema::REST && !(field.description.is_empty() && field.enum_descriptions.is_empty()) {
      Err(String::from(
        "describes fields of any name, and has no description itself",
      ))
    } else {
      Ok(())
    }
  }

  /// Checks the names that exist without a definition: each once, as a header could name it, and of a kind.
  fn check_built_in(&mut self) {
    let schemas: &'a LtxSchemaSet = self.schemas;

    // Names beside one value are refused with the value.
    for (name, schema) in schemas
      .iter()
      .filter(|(_, schema)| !schema.built_in.is_empty() && schema.value.is_none())
    {
      let checked: Result<(), String> = match schema.kind {
        Some(_) => Self::check_enum(&schema.built_in).and_then(|()| Self::check_definition_names(&schema.built_in)),
        None => Err(String::from("names definitions of a kind, which '@kind' gives")),
      };

      if let Err(message) = checked {
        self.refuse(name, LtxSchemaKeyword::BuiltIn.as_name(), message);
      }
    }
  }

  /// Checks that the word of a call is that of a field the schema has, which takes one of several words.
  fn check_calls(&mut self) {
    let schemas: &'a LtxSchemaSet = self.schemas;

    for (name, schema) in schemas.iter() {
      let Some(call) = &schema.call else {
        continue;
      };
      let message: Option<String> = match schema.fields.get(call) {
        None => Some(LtxSchemaKeyword::describe_unknown(
          "field of the schema",
          call,
          schema.fields.keys().map(String::as_str),
        )),
        // One whose line does not read takes any value, and is reported there.
        Some(field) if field.value == LtxSchemaType::ANY || self.is_unknown(&field.value) => None,
        Some(field) => schemas
          .list_alternatives(&field.value)
          .iter()
          .all(|value| !matches!(value, LtxSchemaType::Enum(_)))
          .then(|| format!("names '{call}', which takes no word of an 'enum'")),
      };

      if let Some(message) = message {
        self.refuse(name, LtxSchemaKeyword::Call.as_name(), message);
      }
    }
  }

  /// Checks that a header of a definition can have each of `names`, which may have dots.
  fn check_definition_names(names: &[String]) -> Result<(), String> {
    let is_header_name = |name: &str| {
      name.split('.').all(|part| {
        !part.is_empty()
          && part
            .chars()
            .all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || matches!(it, '_' | '-'))
      })
    };

    match names.iter().find(|name| !is_header_name(name)) {
      Some(name) => Err(format!(
        "lists '{name}', which no definition can have as its name: write lowercase letters, digits, '_' and '-'"
      )),
      None => Ok(()),
    }
  }

  /// Checks that a header can name each kind, and that no two schemas govern one.
  fn check_kinds(&mut self) {
    let mut governed: BTreeMap<&str, &str> = BTreeMap::new();
    let schemas: &'a LtxSchemaSet = self.schemas;

    for (name, schema) in schemas.iter() {
      // A kind beside one value is refused with the value.
      let Some(kind) = schema.kind.as_deref().filter(|_| schema.value.is_none()) else {
        continue;
      };

      if kind.is_empty() {
        self.refuse(name, LtxSchemaKeyword::Kind.as_name(), "names no kind");

        continue;
      }

      if kind.contains(|it: char| it == '"' || it == '.' || it.is_whitespace()) {
        self.refuse(
          name,
          LtxSchemaKeyword::Kind.as_name(),
          format!("takes the kind as a header names it, not '{kind}'"),
        );

        continue;
      }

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

  /// Returns the first schema that `value` names and the set does not have.
  pub(crate) fn find_unresolved<'v>(&self, value: &'v LtxSchemaType) -> Option<&'v str> {
    match value {
      LtxSchemaType::Schema(name) | LtxSchemaType::Reference(name) if self.schemas.get(name).is_none() => Some(name),
      _ => value
        .list_inner()
        .into_iter()
        .find_map(|inner| self.find_unresolved(inner)),
    }
  }

  /// Checks that each word that `field` describes or maps is one of its own, and that one it maps leads to a schema
  /// with fields.
  fn check_words(&mut self, schema: &str, declaration: &str, field: &LtxSchemaField) {
    let schemas: &'a LtxSchemaSet = self.schemas;
    let is_unknown: bool = self.is_unknown(&field.value);
    let is_word =
      |keyword: LtxSchemaKeyword, word: &str| -> bool { is_unknown || schemas.has_word(&field.value, keyword, word) };
    let create_unknown = |word: &str| -> LtxSchemaDefect {
      LtxSchemaDefect::new(schema, declaration, format!("'{word}' is no word of the field"))
    };

    for word in field.enum_descriptions.keys() {
      if !is_word(LtxSchemaKeyword::EnumDescriptions, word) {
        self.push(LtxSchemaDefect {
          word: Some((LtxSchemaKeyword::EnumDescriptions, word.clone())),
          ..create_unknown(word)
        });
      }
    }

    for (word, target) in &field.mapping {
      let defect: LtxSchemaDefect = if !is_word(LtxSchemaKeyword::Mapping, word) {
        create_unknown(word)
      } else {
        match self.schemas.get(target) {
          None => self.create_unresolved(schema, declaration, target),
          // One refused may be meant to have fields.
          Some(joined) if joined.value.is_some() && !self.is_refused(target) => LtxSchemaDefect::new(
            schema,
            declaration,
            format!("maps to ${target}, which describes one value and has no fields"),
          ),
          Some(_) => continue,
        }
      };

      self.push(LtxSchemaDefect {
        word: Some((LtxSchemaKeyword::Mapping, word.clone())),
        ..defect
      });
    }
  }

  /// Refuses each declaration whose lead, followed by those of `list_leads` alone, returns to its own schema.
  pub(crate) fn check_loops(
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
            word: lead.word.map(|word| (LtxSchemaKeyword::Mapping, String::from(word))),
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

  /// Returns the schemas that no value of `schema` is without: those of its required parts, and those its defaults
  /// join.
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
          LtxSchemaPresence::Default(LtxValue::Text(word)) => field.mapping.get(word)?,
          LtxSchemaPresence::Default(_) | LtxSchemaPresence::Optional => return None,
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
