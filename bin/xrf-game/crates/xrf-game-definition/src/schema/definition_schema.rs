use xrf_text::EditDistance;

use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::tree::definition_entry::DefinitionEntry;

/// Fields of a definition or of a part of one, used for its reading, its checks and its documentation.
#[derive(Clone, Debug)]
pub struct DefinitionSchema {
  /// Description for a person.
  pub help: &'static str,
  pub fields: Vec<DefinitionFieldSchema>,
}

impl DefinitionSchema {
  /// Returns whether some field must be written, so a part with this schema cannot be left out.
  pub(crate) fn is_required(&self) -> bool {
    self.fields.iter().any(DefinitionFieldSchema::is_required)
  }

  /// Returns the field at `path`, which must be a value or a list of values.
  ///
  /// # Errors
  ///
  /// Returns the reason no such field is at `path`.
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
      (DefinitionShape::Records(record), Some(rest)) => {
        let (number, rest) = rest
          .split_once('.')
          .map_or((rest, None), |(number, rest)| (number, Some(rest)));

        if !DefinitionEntry::is_numbered(number) {
          return Err(DefinitionPathError::Misshapen {
            path: format!("{name}.{number}"),
            reason: "is a record of a list, which is named by its number: write 1, 2, 3",
          });
        }

        match rest {
          Some(rest) => record()
            .find_field(rest)
            .map_err(|error| error.into_nested(&format!("{name}.{number}"))),
          None => refuse("is a list of records, each holding fields of its own, not a value"),
        }
      }
    }
  }
}

impl DefinitionSchema {
  /// Returns the parts around the field at `path` that exist only through their written fields, the outermost first.
  ///
  /// These are the parts that may be left out, and the records of lists.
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
  /// Prefixes the error's path with `parent`, the path of the enclosing part.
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
