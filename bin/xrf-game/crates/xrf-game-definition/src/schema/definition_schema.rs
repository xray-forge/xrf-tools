use xrf_definition::{
  DefinitionCallHolder, DefinitionCallParameter, DefinitionCallPlace, DefinitionCallSignature, DefinitionCallWalk,
  DefinitionCalls, DefinitionEntry,
};
use xrf_text::EditDistance;

use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_variants::DefinitionVariants;

/// Fields of a definition or of a part of one, used for its reading, its checks and its documentation.
#[derive(Clone, Debug)]
pub struct DefinitionSchema {
  /// Name for a part that several fields hold: its Rust type in snake case, where it is derived.
  pub name: &'static str,
  /// Description for a person.
  pub help: &'static str,
  pub fields: Vec<DefinitionFieldSchema>,
  /// Further fields that the word of one of `fields` picks.
  pub variants: Option<DefinitionVariants>,
}

impl DefinitionSchema {
  /// Returns whether some field must be written, so a part with this schema cannot be left out.
  pub(crate) fn is_required(&self) -> bool {
    self.fields.iter().any(DefinitionFieldSchema::is_required)
  }

  /// Returns whether the field `name` holds parts, which may stand under headers of their own.
  pub fn has_part(&self, name: &str) -> bool {
    self.list_parts().any(|part| part == name)
  }

  /// Returns the names of the fields that hold parts.
  pub(crate) fn list_parts(&self) -> impl Iterator<Item = &'static str> + Clone {
    self
      .fields
      .iter()
      .filter(|field| field.shape.holds_parts())
      .map(|field| field.name)
  }

  /// Returns the calls that the part is written as, `None` for one written as a record alone.
  pub fn find_calls(&self) -> Option<DefinitionCalls> {
    let variants: &DefinitionVariants = self.variants.as_ref().filter(|variants| variants.is_call)?;

    Some(DefinitionCalls::new(
      variants.field,
      variants.variants.iter().map(|variant| {
        let parameters = variant.schema.fields.iter().map(|field| DefinitionCallParameter {
          name: field.name,
          is_optional: !field.is_required(),
          is_map: matches!(
            field.shape,
            DefinitionShape::NamedValues(_) | DefinitionShape::ReferenceValues { .. }
          ),
        });

        (variant.name, DefinitionCallSignature::new(parameters))
      }),
    ))
  }

  /// Describes the call of `word` that the part is written as, for a person: `give_item(object, item)`. Returns `None`
  /// for a part written as a record alone.
  pub fn describe_call(&self, word: &str) -> Option<String> {
    self.find_calls()?.describe(word)
  }

  /// Returns the places inside the part where calls may stand for records.
  pub(crate) fn list_call_places(&'static self) -> Vec<DefinitionCallPlace> {
    DefinitionCallWalk::new(
      |schema: &'static Self| {
        schema
          .fields
          .iter()
          .filter_map(|field| {
            let holder: DefinitionCallHolder = match field.shape {
              DefinitionShape::Records(_) => DefinitionCallHolder::List,
              DefinitionShape::Map(_) | DefinitionShape::OrderedMap(_) => DefinitionCallHolder::Map,
              _ => DefinitionCallHolder::Part,
            };

            Some((field.name, holder, field.shape.get_part()?))
          })
          .collect()
      },
      Self::find_calls,
    )
    .list_places(self)
  }

  /// Returns the field at `path`, which must be a value or a list of values. `find_text` returns the text written at a
  /// path, by which the variant of a part is known.
  ///
  /// # Errors
  ///
  /// Returns the reason no such field is at `path`.
  pub(crate) fn find_field(
    &self,
    path: &str,
    find_text: &dyn Fn(&str) -> Option<String>,
  ) -> Result<DefinitionFieldSchema, DefinitionPathError> {
    let (name, rest) = path
      .split_once('.')
      .map_or((path, None), |(name, rest)| (name, Some(rest)));
    let field: &DefinitionFieldSchema = self.find_named(name, find_text)?;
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
      (DefinitionShape::Map(_) | DefinitionShape::OrderedMap(_), None) => {
        refuse("holds parts, each under a name of its own, not a value")
      }
      (DefinitionShape::NamedValues(_), None) => refuse("holds values, each under a name of its own, not one"),
      (DefinitionShape::NamedValues(_), Some(rest)) if rest.contains('.') => {
        refuse("holds values, each under a name without a dot")
      }
      (DefinitionShape::NamedValues(_) | DefinitionShape::ReferenceValues { .. }, Some(_)) => Ok(*field),
      (DefinitionShape::ReferenceValues { .. }, None) => {
        refuse("holds values, each under the name of a definition, not one")
      }
      (DefinitionShape::Part(part), Some(rest)) => part()
        .find_field(rest, &|path| find_text(&format!("{name}.{path}")))
        .map_err(|error| error.into_nested(name)),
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
            .find_field(rest, &|path| find_text(&format!("{name}.{number}.{path}")))
            .map_err(|error| error.into_nested(&format!("{name}.{number}"))),
          None => refuse("is a list of records, each holding fields of its own, not a value"),
        }
      }
      (DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part), Some(rest)) => {
        let (key, rest) = rest
          .split_once('.')
          .map_or((rest, None), |(key, rest)| (key, Some(rest)));
        let refuse = |reason: &'static str| {
          Err(DefinitionPathError::Misshapen {
            path: format!("{name}.{key}"),
            reason,
          })
        };

        if DefinitionEntry::is_numbered(key) {
          return refuse("is a part under a name of its own, which is no number");
        }

        match rest {
          Some(rest) => part()
            .find_field(rest, &|path| find_text(&format!("{name}.{key}.{path}")))
            .map_err(|error| error.into_nested(&format!("{name}.{key}"))),
          None => refuse("holds fields of its own, not a value"),
        }
      }
    }
  }

  /// Returns the field `name` of this part itself or of the variant written, which `find_text` knows.
  ///
  /// # Errors
  ///
  /// Returns that nothing reads the field, or that no variant is picked which might.
  fn find_named(
    &self,
    name: &str,
    find_text: &dyn Fn(&str) -> Option<String>,
  ) -> Result<&DefinitionFieldSchema, DefinitionPathError> {
    if let Some(field) = self.fields.iter().find(|field| field.name == name) {
      return Ok(field);
    }

    let picked: &[DefinitionFieldSchema] = match &self.variants {
      Some(variants) => match find_text(variants.field).and_then(|word| variants.find(&word)) {
        Some(variant) => &variant.schema.fields,
        None => {
          return Err(DefinitionPathError::Unpicked {
            path: String::from(name),
            field: variants.field,
          });
        }
      },
      None => &[],
    };

    picked
      .iter()
      .find(|field| field.name == name)
      .ok_or_else(|| DefinitionPathError::Unknown {
        path: String::from(name),
        closest: EditDistance::find_closest(name, self.fields.iter().chain(picked).map(|field| field.name)),
      })
  }
}

impl DefinitionSchema {
  /// Returns whether the field at `path` holds named parts whose order counts.
  pub(crate) fn is_ordered(&self, path: &str) -> bool {
    let (name, rest) = path
      .split_once('.')
      .map_or((path, None), |(name, rest)| (name, Some(rest)));
    let Some(field) = self.fields.iter().find(|field| field.name == name) else {
      return false;
    };

    match (field.shape, rest) {
      (DefinitionShape::OrderedMap(_), None) => true,
      (DefinitionShape::Part(part), Some(rest)) => part().is_ordered(rest),
      (DefinitionShape::Records(part) | DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part), Some(rest)) => {
        rest.split_once('.').is_some_and(|(_, rest)| part().is_ordered(rest))
      }
      _ => false,
    }
  }

  /// Returns whether the part at `path` is a record of a list or a named part of a map.
  pub(crate) fn is_record(&self, path: &str) -> bool {
    let Some((name, rest)) = path.split_once('.') else {
      return false;
    };
    let Some(field) = self.fields.iter().find(|field| field.name == name) else {
      return false;
    };

    match field.shape {
      DefinitionShape::Part(part) => part().is_record(rest),
      DefinitionShape::Records(part) | DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part) => {
        rest.split_once('.').is_none_or(|(_, rest)| part().is_record(rest))
      }
      DefinitionShape::Value(_)
      | DefinitionShape::List(_)
      | DefinitionShape::NamedValues(_)
      | DefinitionShape::ReferenceValues { .. } => false,
    }
  }

  /// Returns the parts around the field at `path` that exist only through their written fields, the outermost first.
  ///
  /// These are the parts that may be left out, the records of lists and the parts of maps.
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
        DefinitionShape::Value(_)
        | DefinitionShape::List(_)
        | DefinitionShape::NamedValues(_)
        | DefinitionShape::ReferenceValues { .. } => break,
        DefinitionShape::Part(part) => {
          if field.presence == DefinitionPresence::Optional {
            parts.push(walked.clone());
          }

          schema = part();
        }
        DefinitionShape::Records(part) | DefinitionShape::Map(part) | DefinitionShape::OrderedMap(part) => {
          let Some(key) = names.next() else {
            break;
          };

          walked.push('.');
          walked.push_str(key);
          parts.push(walked.clone());
          schema = part();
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
      Self::Unpicked { path, field } => Self::Unpicked {
        path: format!("{parent}.{path}"),
        field,
      },
    }
  }
}
