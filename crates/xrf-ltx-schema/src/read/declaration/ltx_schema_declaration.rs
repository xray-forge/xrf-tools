use xrf_error::XrfError;
use xrf_ltx::{LtxValue, fold_section_name};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::read::declaration::ltx_schema_record::LtxSchemaRecord;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Reader of what a line of a schema says: a name with its marks, or a record in braces.
///
/// Every error is phrased with the field as its subject.
pub(crate) struct LtxSchemaDeclaration;

impl LtxSchemaDeclaration {
  /// Mark before a name: the field may be left out.
  pub(crate) const OPTIONAL_MARK: char = '?';

  /// Mark after a name: the field is a list.
  pub(crate) const LIST_MARK: &'static str = "[]";

  /// Reads the whole `text` of a field's line.
  pub(crate) fn read_field(text: &str) -> Result<LtxSchemaField, String> {
    match &Self::parse(text)? {
      LtxValue::Text(name) => {
        let (presence, name) = match name.strip_prefix(Self::OPTIONAL_MARK) {
          Some(name) => (LtxSchemaPresence::Optional, name),
          None => (LtxSchemaPresence::Required, name.as_str()),
        };
        let value: LtxSchemaType = match name.strip_suffix(Self::LIST_MARK) {
          Some(name) => LtxSchemaType::List {
            items: Box::new(Self::read_name(name)?),
            min_items: None,
            max_items: None,
          },
          None => Self::read_name(name)?,
        };

        Ok(LtxSchemaField::new(value, presence))
      }
      LtxValue::List(_) => Err(Self::refuse_list()),
      LtxValue::Record(fields) => {
        let record: LtxSchemaRecord<'_> = LtxSchemaRecord::read(fields)?;

        Ok(LtxSchemaField::new(
          record.read_type()?,
          record.read_presence()?.unwrap_or_default(),
        ))
      }
    }
  }

  /// Reads the whole `text` of a line that lists names.
  pub(crate) fn read_names(text: &str) -> Result<Vec<String>, String> {
    let LtxValue::List(items) = Self::parse(text)? else {
      return Err(String::from("takes a list in square brackets"));
    };

    items
      .into_iter()
      .map(|item| match item {
        LtxValue::Text(name) => Ok(name),
        item => Err(format!("lists '{item}', which is no name")),
      })
      .collect()
  }

  /// Reads the whole `text` of a line that describes a type, for whatever is written.
  pub(crate) fn read_always(text: &str) -> Result<LtxSchemaField, String> {
    Self::read_field(text).and_then(|field| match field.presence {
      LtxSchemaPresence::Required => Ok(LtxSchemaField {
        presence: LtxSchemaPresence::Optional,
        ..field
      }),
      LtxSchemaPresence::Optional | LtxSchemaPresence::Default(_) => Err(String::from(
        "describes what is written, so it is neither optional nor has a default",
      )),
    })
  }

  /// Reads a type inside another: a name without marks, or a record.
  pub(crate) fn read_type(written: &LtxValue) -> Result<LtxSchemaType, String> {
    match written {
      LtxValue::Text(name) => Self::read_name(name),
      LtxValue::List(_) => Err(Self::refuse_list()),
      LtxValue::Record(fields) => {
        let record: LtxSchemaRecord<'_> = LtxSchemaRecord::read(fields)?;
        let value: LtxSchemaType = record.read_type()?;

        match record.read_presence()? {
          None => Ok(value),
          Some(_) => Err(String::from(
            "has 'optional' or 'default' inside its type: they belong to the whole field",
          )),
        }
      }
    }
  }

  /// Reads the name of a type or a schema.
  pub(crate) fn read_name(name: &str) -> Result<LtxSchemaType, String> {
    if name.is_empty() {
      return Err(String::from("says no type"));
    }

    if name.contains(Self::OPTIONAL_MARK) || name.contains(Self::LIST_MARK) {
      return Err(format!(
        "has a mark out of place in '{name}': '?' stands before and '[]' after the name of a whole field"
      ));
    }

    if let Some(schema) = name.strip_prefix('$') {
      return Ok(LtxSchemaType::Schema(Self::read_schema_name(schema)));
    }

    LtxSchemaScalar::find(name).map(LtxSchemaType::scalar).ok_or_else(|| {
      LtxSchemaKeyword::describe_unknown(
        "type",
        name,
        LtxSchemaScalar::ALL.into_iter().map(LtxSchemaScalar::as_name),
      )
    })
  }

  /// Returns `name`, written after a `$`, as schemas are stored: in one case, since the names of sections have none.
  pub(crate) fn read_schema_name(name: &str) -> String {
    fold_section_name(name).into_owned()
  }

  fn parse(text: &str) -> Result<LtxValue, String> {
    LtxValue::parse(text).map_err(|error| match error {
      XrfError::Syntax { message, .. } => message,
      error => error.to_string(),
    })
  }

  fn refuse_list() -> String {
    String::from("is a bare list of types: write { tuple = [..] }")
  }
}
