use std::borrow::Cow;

use xrf_ltx::{Ltx, Section, fold_section_name};
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaFields, LtxSchemaMatch, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};
use xrf_text::EditDistance;

use crate::schema::ltx_section_check::LtxSectionCheck;
use crate::schema::ltx_section_issue::LtxSectionIssue;
use crate::schema::ltx_section_schema::LtxSectionSchema;

/// Checks the sections of one resolved config against the schemas they take.
#[derive(Clone, Copy, Debug)]
pub struct LtxSectionChecker<'a> {
  schemas: &'a LtxSchemaSet,
  ltx: &'a Ltx,
}

impl<'a> LtxSectionChecker<'a> {
  /// Field of a section that names its schema, as `$name`.
  pub const SCHEMA_FIELD: &'static str = "$schema";

  pub fn new(schemas: &'a LtxSchemaSet, ltx: &'a Ltx) -> Self {
    Self { schemas, ltx }
  }

  /// Checks the section `name`. Returns `None` when it takes no schema, or names one that may be lost with a file that
  /// does not read, which is reported itself.
  pub fn check(&self, name: &str, section: &'a Section) -> Option<LtxSectionCheck<'a>> {
    let taken: LtxSectionSchema<'a> = self.find_schema(name, section)?;
    let mut check: LtxSectionCheck<'a> = LtxSectionCheck::default();

    match taken.schema {
      Some(schema) => self.check_fields(schema, section, &mut check),
      None if !self.schemas.is_complete() => return None,
      None => check.issues.push(LtxSectionIssue {
        field: None,
        message: self.describe_undeclared(&taken.name),
      }),
    }

    Some(check)
  }

  /// Returns the schema of the section `name`: the one its `$schema` names, written there or in a parent, else for a
  /// name such as `wounded@guard` the schema `$wounded`, if there is one.
  pub fn find_schema(&self, name: &str, section: &Section) -> Option<LtxSectionSchema<'a>> {
    if let Some(written) = section.get(Self::SCHEMA_FIELD) {
      return Some(LtxSectionSchema {
        name: String::from(written),
        schema: written
          .strip_prefix('$')
          .and_then(|schema| self.schemas.get(&fold_section_name(schema))),
      });
    }

    let (name, _) = name.split_once('@')?;
    let name: Cow<'_, str> = fold_section_name(name);

    self.schemas.get(&name).map(|schema| LtxSectionSchema {
      name: format!("${name}"),
      schema: Some(schema),
    })
  }

  /// Returns the fields that `schema` describes for `section`, with those that the words written there join.
  pub fn join_fields(&self, schema: &'a LtxSchema, section: &Section) -> LtxSchemaFields<'a> {
    self.schemas.join_fields(schema, |name| section.get(name))
  }

  /// Returns the reason that `$schema` names no schema with `written`, phrased with the section as its subject.
  fn describe_undeclared(&self, written: &str) -> String {
    let Some(schema) = written.strip_prefix('$') else {
      return format!("names the schema '{written}', and the name of a schema starts with '$'");
    };

    match EditDistance::find_closest(schema, self.schemas.iter().map(|(name, _)| name)) {
      Some(closest) => format!("names the schema '{written}', which no file declares; did you mean '${closest}'?"),
      None => format!("names the schema '{written}', which no file declares"),
    }
  }

  /// Checks each field that `section` writes, then that none it needs is missing.
  fn check_fields(&self, schema: &'a LtxSchema, section: &'a Section, check: &mut LtxSectionCheck<'a>) {
    let fields: LtxSchemaFields<'a> = self.join_fields(schema, section);

    for (name, text) in section.iter().filter(|(name, _)| *name != Self::SCHEMA_FIELD) {
      if let Some(field) = fields.find(name) {
        // Neither a pattern nor `*` can say whether an empty value is allowed, so it is not.
        let may_be_empty: bool = fields.is_named(name) && field.presence != LtxSchemaPresence::Required;

        check.checked_fields.push(name);
        check.issues.extend(
          self
            .check_value(&field.value, text, may_be_empty)
            .into_iter()
            .map(|message| LtxSectionIssue {
              field: Some(String::from(name)),
              message,
            }),
        );
      } else if !fields.is_unpicked() {
        // The word that picks further fields is reported itself, as missing or as no such word.
        check.issues.push(LtxSectionIssue {
          field: Some(String::from(name)),
          message: match EditDistance::find_closest(name, fields.iter().map(|(name, _)| name)) {
            Some(closest) => format!("is not in the schema; did you mean '{closest}'?"),
            None => String::from("is not in the schema"),
          },
        });
      }
    }

    for (name, field) in fields.iter() {
      if field.presence == LtxSchemaPresence::Required && !section.contains_key(name) {
        check.issues.push(LtxSectionIssue {
          field: Some(String::from(name)),
          message: String::from("is missing"),
        });
      }
    }
  }

  /// Returns each reason that `text` is no `value`. A text or a list may be empty when `may_be_empty`.
  fn check_value(&self, value: &LtxSchemaType, text: &str, may_be_empty: bool) -> Vec<String> {
    let text: &str = if text == "\"\"" { "" } else { text };

    match self.schemas.resolve(value) {
      LtxSchemaType::Scalar {
        scalar: LtxSchemaScalar::Any,
        ..
      } => Vec::new(),
      list @ LtxSchemaType::List { .. } => {
        // The engine skips an item with no text.
        let texts: Vec<String> = Self::split_texts(text).filter(|text| !text.is_empty()).collect();

        if texts.is_empty() {
          return (!may_be_empty).then(|| String::from("is empty")).into_iter().collect();
        }

        self
          .schemas
          .check_texts(list, &texts)
          .into_iter()
          .filter_map(|checked| self.take(checked).err())
          .collect()
      }
      LtxSchemaType::Tuple(items) if text.is_empty() && items.iter().any(|item| !item.is_optional) => {
        vec![String::from("is empty")]
      }
      tuple @ LtxSchemaType::Tuple(items) => {
        let texts: Vec<String> = Self::split_texts(text).collect();
        // A value that may be left out may also be empty, with others after it.
        let is_left_out =
          |index: usize| -> bool { texts.len() <= items.len() && texts[index].is_empty() && items[index].is_optional };

        self
          .schemas
          .check_texts(tuple, &texts)
          .into_iter()
          .enumerate()
          .filter(|(index, _)| !is_left_out(*index))
          .filter_map(|(_, checked)| self.take(checked).err())
          .collect()
      }
      value if text.is_empty() && may_be_empty && self.is_text(value) => Vec::new(),
      value => self
        .take(self.schemas.check_text(value, text))
        .err()
        .into_iter()
        .collect(),
    }
  }

  /// Finishes the check of a text: a section that it names must be in the config.
  fn take(&self, checked: Result<LtxSchemaMatch<'_>, String>) -> Result<(), String> {
    match checked? {
      LtxSchemaMatch::Checked | LtxSchemaMatch::Unchecked => Ok(()),
      LtxSchemaMatch::Section { name } if self.ltx.has_section(name) => Ok(()),
      LtxSchemaMatch::Section { name } => Err(format!("names the section '{name}', which the config does not have")),
      LtxSchemaMatch::Reference { schema, .. } => Err(format!(
        "names a ${schema}, and a config has sections alone: its schema needs the type 'section'"
      )),
    }
  }

  /// Returns whether a `value` may be a text, which the engine reads as nothing when it is empty. It reads an empty
  /// number as 0.
  fn is_text(&self, value: &LtxSchemaType) -> bool {
    self.schemas.list_alternatives(value).into_iter().any(|value| {
      matches!(
        value,
        LtxSchemaType::Scalar {
          scalar: LtxSchemaScalar::String | LtxSchemaScalar::Section | LtxSchemaScalar::Condlist,
          ..
        }
      )
    })
  }

  /// Splits `text` at each comma. A config has no list of its own, so quotes and brackets hold nothing together.
  fn split_texts(text: &str) -> impl Iterator<Item = String> {
    text.split(',').map(|text| String::from(text.trim()))
  }
}
