use xrf_text::EditDistance;

use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::tree::definition_entry::DefinitionEntry;

/// What a definition, or one part of it, holds: the one list its reading, its checks and its description all go by.
#[derive(Clone, Debug)]
pub struct DefinitionSchema {
  /// What it is, for a person.
  pub help: &'static str,
  pub fields: Vec<DefinitionFieldSchema>,
}

impl DefinitionSchema {
  /// Whether a part of it cannot be left out, as some field it holds has to be written.
  pub(crate) fn is_required(&self) -> bool {
    self.fields.iter().any(DefinitionFieldSchema::is_required)
  }

  /// Returns the field at `path`, which holds a text.
  ///
  /// # Errors
  ///
  /// Returns why no field that does stands there.
  pub(crate) fn find_field(&self, path: &str) -> Result<DefinitionFieldSchema, DefinitionPathError> {
    let (name, rest) = path
      .split_once('.')
      .map_or((path, None), |(name, rest)| (name, Some(rest)));
    let Some(field) = self.fields.iter().find(|field| field.name == name) else {
      return Err(DefinitionPathError::Unknown {
        path: String::from(name),
        closest: EditDistance::find_closest(name, self.fields.iter().map(|field| field.name)),
      });
    };
    let refuse = |reason: &'static str| {
      Err(DefinitionPathError::Misshapen {
        path: String::from(name),
        reason,
      })
    };

    match (field.shape, rest) {
      (DefinitionShape::Value(_) | DefinitionShape::List(_), None) => Ok(*field),
      (DefinitionShape::Value(_), Some(_)) => refuse("holds one value, not fields of its own"),
      (DefinitionShape::List(_), Some(_)) => refuse("is a list on one line, split by commas"),
      (DefinitionShape::Part(_), None) => refuse("holds fields of its own, not a value"),
      (DefinitionShape::Records(_), None) => {
        refuse("is a list of records, each numbered: write its fields under 1, 2, 3")
      }
      (DefinitionShape::Part(part), Some(rest)) => part().find_field(rest).map_err(|error| error.into_nested(name)),
      (DefinitionShape::Records(record), Some(rest)) => match rest.split_once('.') {
        Some((record_name, _)) if !DefinitionEntry::is_numbered(record_name) => Err(DefinitionPathError::Misshapen {
          path: format!("{name}.{record_name}"),
          reason: "is a record of a list, which is named by its number: write 1, 2, 3",
        }),
        Some((number, rest)) => record()
          .find_field(rest)
          .map_err(|error| error.into_nested(&format!("{name}.{number}"))),
        None => refuse("is a list of records, each holding fields of its own, not a value"),
      },
    }
  }
}

impl DefinitionSchema {
  /// Returns the parts the field at `path` stands in that are there only by what is written in them, the outermost
  /// first: those that may be left out, and the records of lists.
  pub(crate) fn list_optional_parts(&self, path: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut names = path.split('.');
    let mut schema: &Self = self;
    let mut walked: String = String::new();

    while let Some(name) = names.next() {
      let Some(field) = schema.fields.iter().find(|field| field.name == name) else {
        break;
      };

      if !walked.is_empty() {
        walked.push('.');
      }

      walked.push_str(name);

      match field.shape {
        DefinitionShape::Value(_) | DefinitionShape::List(_) => break,
        DefinitionShape::Part(part) => {
          if field.presence == DefinitionPresence::Optional {
            parts.push(walked.clone());
          }

          schema = part();
        }
        DefinitionShape::Records(record) => {
          let Some(number) = names.next() else {
            break;
          };

          walked.push('.');
          walked.push_str(number);
          parts.push(walked.clone());
          schema = record();
        }
      }
    }

    parts
  }
}

impl DefinitionPathError {
  /// The same error seen from the part above, which holds this one at `parent`.
  fn into_nested(self, parent: &str) -> Self {
    match self {
      Self::Unknown { path, closest } => Self::Unknown {
        path: format!("{parent}.{path}"),
        closest,
      },
      Self::Misshapen { path, reason } => Self::Misshapen {
        path: format!("{parent}.{path}"),
        reason,
      },
    }
  }
}
